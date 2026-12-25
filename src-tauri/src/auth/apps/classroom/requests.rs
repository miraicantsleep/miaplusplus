//! How Classroom is asked: Moodle's AJAX calls in batches, and its pages a few at
//! a time.
use super::super::{AuthResult, Connection, Context, read_body_with_limit, read_bytes_with_limit};
use super::{SESSION_EXPIRED, UNAVAILABLE, WEB_PAGE};
use reqwest::{Response, StatusCode, header::LOCATION};
use serde_json::{Value, json};
use std::future::Future;
use tauri::Url;
use tokio::sync::SemaphorePermit;

/// Classroom HTML pages in flight at once across overlapping stages.
pub(in crate::auth::apps) const PAGE_CONCURRENCY: usize = 4;
/// Upper bound on Moodle AJAX calls packed into one `service.php` POST.
pub(super) const MAX_AJAX_BATCH: usize = 24;
const PAGE_LIMIT: usize = 2 * 1024 * 1024;
const AJAX_LIMIT: usize = 1024 * 1024;

impl Connection {
    pub(super) async fn classroom_ajax(
        &self,
        key: &str,
        method: &str,
        args: Value,
        context: &Context,
    ) -> AuthResult<Value> {
        let replies = self
            .classroom_ajax_batch(key, &[(method, args)], context)
            .await?;
        Ok(Value::Array(replies))
    }

    pub(super) async fn classroom_ajax_calls(
        &self,
        key: &str,
        method: &str,
        args: Vec<Value>,
        context: &Context,
    ) -> AuthResult<Value> {
        let calls: Vec<(&str, Value)> = args.into_iter().map(|arg| (method, arg)).collect();
        let replies = self.classroom_ajax_batch(key, &calls, context).await?;
        Ok(Value::Array(replies))
    }

    /// Sends Moodle AJAX calls batched into `service.php` POSTs of at most
    /// `MAX_AJAX_BATCH` calls, sent at the same time. AJAX reads do not hold
    /// Moodle's session lock, so the batches run in parallel on the server.
    /// Gives one reply per call, in the order asked. It is an error only when
    /// no POST was answered, or as soon as one says the session expired.
    pub(in crate::auth::apps) async fn classroom_ajax_batch(
        &self,
        key: &str,
        calls: &[(&str, Value)],
        context: &Context,
    ) -> AuthResult<Vec<Value>> {
        let posts = calls.chunks(MAX_AJAX_BATCH).map(|chunk| async move {
            match self.classroom_ajax_post(key, chunk, context).await {
                Err(error) if error == SESSION_EXPIRED => Err(error),
                replies => Ok((chunk.len(), replies)),
            }
        });
        aligned_replies(futures_util::future::try_join_all(posts).await?)
    }

    /// One `service.php` POST: its replies in the order asked, fewer than
    /// asked when Moodle stopped at an error.
    async fn classroom_ajax_post(
        &self,
        key: &str,
        chunk: &[(&str, Value)],
        context: &Context,
    ) -> AuthResult<Vec<Value>> {
        let mut url = self.url("/lib/ajax/service.php");
        url.query_pairs_mut()
            .append_pair("info", chunk[0].0)
            .append_pair("nosessionupdate", "true")
            .append_pair("sesskey", key);
        let body_limit = AJAX_LIMIT * chunk.len();
        let payload: Vec<Value> = chunk
            .iter()
            .enumerate()
            .map(|(index, (method, args))| {
                json!({ "index": index, "methodname": method, "args": args })
            })
            .collect();
        let response = self
            .read_request(
                self.client
                    .post(url)
                    .header("Referer", self.url("/my/").as_str())
                    .header("Accept", "application/json")
                    .json(&payload),
                context,
            )
            .await?;
        if response.status().is_redirection() || matches!(response.status().as_u16(), 401 | 403) {
            return Err(SESSION_EXPIRED.into());
        }
        if !response.status().is_success() {
            return Err("Classroom is unavailable. Please try again.".into());
        }
        let bytes = read_bytes_with_limit(response, context, body_limit).await?;
        let Value::Array(replies) = serde_json::from_slice(&bytes)
            .map_err(|_| "Classroom returned an invalid response.")?
        else {
            return Err("Classroom returned an invalid response.".into());
        };
        Ok(replies)
    }

    /// One Classroom page as HTML, read once a page slot is free.
    pub(super) async fn classroom_page(&self, path: &str, context: &Context) -> AuthResult<String> {
        let _slot = self.page_slot(context).await?;
        self.read_page(path, context).await
    }

    /// Waits for one of the few page reads allowed at the same time.
    pub(super) async fn page_slot(&self, context: &Context) -> AuthResult<SemaphorePermit<'_>> {
        match self.page_slots.try_acquire() {
            Ok(slot) => Ok(slot),
            Err(_) => context
                .race(self.page_slots.acquire())
                .await?
                .map_err(|_| "Connection cancelled.".into()),
        }
    }

    /// Reads a page for a caller that holds a slot.
    pub(super) async fn read_page(&self, path: &str, context: &Context) -> AuthResult<String> {
        let url = self.url(path);
        let response = self
            .request(
                self.client
                    .get(url.clone())
                    .header("Referer", self.url("/my/").as_str()),
                context,
            )
            .await?;
        if moved_to(&response, &url)?.is_some() {
            return Err(UNAVAILABLE.into());
        }
        if !response.status().is_success() {
            return Err("Classroom is unavailable. Please try again.".into());
        }
        read_body_with_limit(response, context, PAGE_LIMIT).await
    }
}

/// Where Classroom sends the student instead of showing `page`, or `None` when
/// it answered. Being sent to sign in means the session expired. Being sent
/// elsewhere on Classroom, or refused, is about that page alone: a lecturer
/// hid, restricted or removed it. So is another website, such as a file kept
/// in OneDrive, which is never followed from here.
pub(in crate::auth::apps) fn moved_to(response: &Response, page: &Url) -> AuthResult<Option<Url>> {
    let location = response
        .headers()
        .get(LOCATION)
        .and_then(|value| value.to_str().ok());
    destination(response.status(), location, page)
}

fn destination(status: StatusCode, location: Option<&str>, page: &Url) -> AuthResult<Option<Url>> {
    match status.as_u16() {
        401 => return Err(SESSION_EXPIRED.into()),
        403 | 404 | 410 => return Err(UNAVAILABLE.into()),
        _ if !status.is_redirection() => return Ok(None),
        _ => {}
    }
    let next = location
        .and_then(|location| page.join(location).ok())
        .ok_or(UNAVAILABLE)?;
    let sign_in = next
        .path_segments()
        .and_then(|mut parts| parts.next())
        .is_some_and(|first| matches!(first, "login" | "auth"));
    if next.origin() == page.origin() && !sign_in {
        return Ok(Some(next));
    }
    // Classroom itself, or a host that signs ITS students in.
    let expired = next
        .host_str()
        .is_some_and(|host| host == "login.microsoftonline.com" || host.ends_with(".its.ac.id"));
    Err(if expired { SESSION_EXPIRED } else { WEB_PAGE }.into())
}

/// One reply per call, from the size and outcome of each POST. Moodle stops a
/// POST at its first error, and a whole POST can fail, so every call left
/// without a reply gets an error as its own: without it, each later reply
/// would be read as the answer to an earlier call. It is an error only when
/// no POST was answered.
fn aligned_replies(posts: Vec<(usize, AuthResult<Vec<Value>>)>) -> AuthResult<Vec<Value>> {
    let mut aligned = Vec::new();
    let mut answered = false;
    let mut failure = None;
    for (calls, replies) in posts {
        let mut replies = match replies {
            Ok(replies) => {
                answered = true;
                replies
            }
            Err(error) => {
                failure.get_or_insert(error);
                Vec::new()
            }
        };
        replies.resize(calls, json!({ "error": true }));
        aligned.append(&mut replies);
    }
    match failure {
        Some(error) if !answered => Err(error),
        _ => Ok(aligned),
    }
}

/// Sends every call in one batch and reads the replies. Because Moodle stops
/// at the first error, one bad call can leave many without an answer, so
/// those are asked once more, as one batch. A call Moodle did answer with an
/// error goes last in it, where failing again stops nothing else. A call with
/// no answer after that is `None`. A first batch that failed as a whole is an
/// error, unless `repeat_failed` has it asked once more too.
pub(super) async fn batch_answers<T, Fut>(
    calls: Vec<Value>,
    context: &Context,
    request: impl Fn(Vec<Value>) -> Fut,
    read: impl Fn(Value) -> AuthResult<T>,
    repeat_failed: bool,
) -> AuthResult<Vec<Option<T>>>
where
    Fut: Future<Output = AuthResult<Value>>,
{
    let mut answers: Vec<Option<T>> = calls.iter().map(|_| None).collect();
    let mut asked: Vec<usize> = (0..calls.len()).collect();
    for again in [false, true] {
        // A lone call would only be repeated.
        if again && (calls.len() < 2 || asked.is_empty() || context.check().is_err()) {
            break;
        }
        let batch = asked.iter().map(|index| calls[*index].clone()).collect();
        let replies = match request(batch).await {
            Ok(Value::Array(replies)) => replies,
            Ok(reply) => vec![reply],
            Err(error) if error == SESSION_EXPIRED => return Err(error),
            // What the first batch brought still counts.
            Err(_) if again => break,
            Err(_) if repeat_failed => continue,
            Err(error) => return Err(error),
        };
        let mut replies = replies.into_iter();
        let (mut unanswered, mut refused) = (Vec::new(), Vec::new());
        for index in asked {
            let reply = replies.next().unwrap_or_default();
            let exception = reply.get("exception").is_some();
            match read(reply) {
                Ok(answer) => answers[index] = Some(answer),
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) if exception => refused.push(index),
                Err(_) => unanswered.push(index),
            }
        }
        unanswered.append(&mut refused);
        asked = unanswered;
    }
    Ok(answers)
}

/// The data of a single AJAX reply, with Moodle's errors mapped.
pub(super) fn ajax_result(reply: Value) -> AuthResult<Value> {
    let result = reply.get(0).unwrap_or(&reply);
    let exception = result.get("exception").unwrap_or(result);
    let error_code = exception.get("errorcode").and_then(Value::as_str);
    if matches!(
        error_code,
        Some("invalidsesskey" | "requireloginerror" | "requirelogin" | "servicerequireslogin")
    ) {
        return Err(SESSION_EXPIRED.into());
    }
    if result.get("error").and_then(Value::as_bool) != Some(false) {
        return Err("Classroom could not load this data. Please retry.".into());
    }
    Ok(result.get("data").cloned().unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::super::super::stand_in;
    use super::super::{
        deadlines::MONTH,
        testing::{calendar_month, context, courses_asked, exception, origin},
    };
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn every_call_keeps_its_own_reply_when_a_post_goes_wrong() {
        const POST: u64 = MAX_AJAX_BATCH as u64;
        let server = stand_in::serve(|_, body, stream| {
            let asked = courses_asked(body);
            let mut replies: Vec<Value> = asked
                .iter()
                .map(|id| json!({ "error": false, "data": id }))
                .collect();
            match asked[0] / POST {
                // The sixth call of the first POST fails, and ends it.
                0 => {
                    replies.truncate(5);
                    replies.push(exception());
                }
                1 => return stand_in::reply(stream, "500 Internal Server Error", ""),
                _ => {}
            }
            stand_in::reply(stream, "200 OK", &json!(replies).to_string());
        });
        let calls: Vec<(&str, Value)> = (0..2 * POST + 10)
            .map(|id| (MONTH, json!({ "courseid": id })))
            .collect();
        let replies = stand_in::classroom(server, Duration::from_secs(20))
            .classroom_ajax_batch("key", &calls, &context())
            .await
            .unwrap();
        assert_eq!(replies.len(), calls.len());
        for (id, reply) in (0..).zip(replies) {
            if (5..2 * POST).contains(&id) {
                assert!(ajax_result(reply).is_err(), "call {id} was not answered");
            } else {
                assert_eq!(ajax_result(reply), Ok(json!(id)));
            }
        }
    }

    #[test]
    fn a_batch_fails_only_when_no_post_was_answered() {
        let failed = |message: &str| (2, Err(message.to_owned()));
        assert_eq!(
            aligned_replies(vec![failed("First."), failed("Second.")]),
            Err("First.".into())
        );
        let replies =
            aligned_replies(vec![failed("First."), (1, Ok(vec![calendar_month(3)]))]).unwrap();
        assert_eq!(replies.len(), 3);
        assert_eq!(replies[2], calendar_month(3));
        assert_eq!(aligned_replies(Vec::new()), Ok(Vec::new()));
    }

    #[tokio::test]
    async fn an_expired_session_does_not_wait_for_other_posts() {
        let server = stand_in::serve(|_, body, stream| {
            if courses_asked(body)[0] == 0 {
                std::thread::sleep(Duration::from_secs(30));
            }
            stand_in::reply(stream, "303 See Other\r\nLocation: /login/index.php", "");
        });
        let connection = stand_in::classroom(server, Duration::from_secs(60));
        let calls: Vec<(&str, Value)> = (0..=MAX_AJAX_BATCH)
            .map(|id| (MONTH, json!({ "courseid": id })))
            .collect();
        let context = context();
        let replies = connection.classroom_ajax_batch("key", &calls, &context);
        let replies = tokio::time::timeout(Duration::from_secs(10), replies)
            .await
            .expect("it should end with the first POST");
        assert_eq!(replies, Err(SESSION_EXPIRED.into()));
    }

    /// Runs `batch_answers` for calls 1 to `calls`, and lists what each batch
    /// asked.
    async fn batches(
        calls: u64,
        repeat_failed: bool,
        reply: impl Fn(&[u64]) -> AuthResult<Value>,
    ) -> (AuthResult<Vec<Option<Value>>>, Vec<Vec<u64>>) {
        let asked = std::cell::RefCell::new(Vec::new());
        let calls = (1..=calls).map(Value::from).collect();
        let answers = batch_answers(
            calls,
            &context(),
            |batch| {
                let batch: Vec<u64> = batch.iter().filter_map(Value::as_u64).collect();
                let reply = reply(&batch);
                asked.borrow_mut().push(batch);
                std::future::ready(reply)
            },
            ajax_result,
            repeat_failed,
        )
        .await;
        (answers, asked.into_inner())
    }

    #[tokio::test]
    async fn only_what_has_no_answer_is_asked_again() {
        let ok = |data: u64| json!({ "error": false, "data": data });
        let down = || Err::<Value, String>("Classroom is unavailable.".into());
        // Nothing was answered: an error, or a second try when asked for.
        let (answers, asked) = batches(2, false, |_| down()).await;
        assert_eq!(answers, Err("Classroom is unavailable.".into()));
        assert_eq!(asked, [[1, 2]]);
        let (answers, asked) = batches(2, true, |_| down()).await;
        assert_eq!(answers, Ok(vec![None, None]));
        assert_eq!(asked, [[1, 2], [1, 2]]);

        // A lone call would only be repeated.
        let (answers, asked) = batches(1, true, |_| Ok(json!([exception()]))).await;
        assert_eq!(answers, Ok(vec![None]));
        assert_eq!(asked, [[1]]);

        // One answered batch is enough to say what is missing.
        let (answers, asked) = batches(2, false, |batch| match batch {
            [1, 2] => Ok(json!([ok(1)])),
            _ => down(),
        })
        .await;
        assert_eq!(answers, Ok(vec![Some(json!(1)), None]));
        assert_eq!(asked, [vec![1, 2], vec![2]]);

        // An expired session ends it, whichever batch says so.
        let (answers, asked) = batches(2, true, |_| Err(SESSION_EXPIRED.into())).await;
        assert_eq!(answers, Err(SESSION_EXPIRED.into()));
        assert_eq!(asked, [[1, 2]]);
        let (answers, _) = batches(2, true, |batch| match batch {
            [1, 2] => Ok(json!([ok(1)])),
            _ => Err(SESSION_EXPIRED.into()),
        })
        .await;
        assert_eq!(answers, Err(SESSION_EXPIRED.into()));
    }

    #[test]
    fn only_a_sign_in_redirect_means_the_session_expired() {
        let page = origin().join("/mod/assign/view.php?id=45").unwrap();
        let went = |status: u16, location: Option<&str>| {
            destination(StatusCode::from_u16(status).unwrap(), location, &page)
        };
        assert_eq!(went(200, None), Ok(None));
        assert_eq!(went(500, None), Ok(None));
        for location in [
            "/login/index.php",
            "https://classroom.its.ac.id/login/index.php?loginredirect=1",
            "/auth/oidc/?source=loginpage",
            "https://my.its.ac.id/authorize?client_id=1",
            "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
            "http://classroom.its.ac.id/course/view.php?id=9",
        ] {
            assert_eq!(went(303, Some(location)), Err(SESSION_EXPIRED.into()));
        }
        for location in [
            "https://its365-my.sharepoint.com/slides.pdf",
            "https://classroom.its.ac.id.example.com/course/view.php?id=9",
            "https://notits.ac.id/login/index.php",
            "https://example.com/login",
        ] {
            assert_eq!(went(303, Some(location)), Err(WEB_PAGE.into()));
        }
        assert_eq!(went(401, None), Err(SESSION_EXPIRED.into()));
        for location in [
            "/course/view.php?id=9",
            "https://classroom.its.ac.id/course/section.php?id=9",
            "/enrol/index.php?id=9",
            "/loginhelp.php",
            "view.php?id=45",
        ] {
            let next = page.join(location).unwrap();
            assert_eq!(went(303, Some(location)), Ok(Some(next)));
        }
        for status in [303, 403, 404, 410] {
            assert_eq!(went(status, None), Err(UNAVAILABLE.into()));
        }
    }
}
