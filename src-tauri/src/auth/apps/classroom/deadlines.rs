//! What is due: the action timeline, and the month calendars that also list work
//! already done.
use super::super::{AuthResult, Connection, Context, fresh};
use super::{
    DAY, PAGE_TTL, SESSION_EXPIRED, WIB_OFFSET,
    requests::{ajax_result, batch_answers},
    submissions::Submission,
    text::{course_name, plain_text},
    timestamp,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashSet, future::Future, time::Instant};
use tauri::Url;

const TIMELINE: &str = "core_calendar_get_action_events_by_timesort";
pub(super) const MONTH: &str = "core_calendar_get_calendar_monthly_view";
/// Moodle's `CALENDAR_MAX_LIMIT` for `get_action_events_by_timesort` is 50.
const PAGE_SIZE: usize = 50;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomTimeline {
    deadlines: Vec<Deadline>,
    from: u64,
    through: u64,
    refreshed_at: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Deadline {
    pub(super) id: u64,
    pub(super) title: String,
    pub(super) course: String,
    pub(super) due_at: u64,
    pub(super) url: String,
    pub(super) kind: Kind,
    pub(super) submission: Submission,
    /// Classroom gives no due date; due at the end of the week it opened.
    pub(super) undated: bool,
    /// Undated, and Moodle shows no opening date either: there is no date
    /// to show, so `due_at` means nothing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) dateless: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Kind {
    Assign,
    Quiz,
    Forum,
    Lesson,
    Workshop,
    Other,
}

impl Kind {
    fn of(module: &str) -> Self {
        match module {
            "assign" => Self::Assign,
            "quiz" => Self::Quiz,
            "forum" => Self::Forum,
            "lesson" => Self::Lesson,
            "workshop" => Self::Workshop,
            _ => Self::Other,
        }
    }
}

#[derive(Deserialize)]
struct CalendarPage {
    events: Vec<CalendarEvent>,
}

#[derive(Clone, Deserialize)]
pub(in crate::auth::apps) struct CalendarEvent {
    pub(super) id: u64,
    name: String,
    activityname: Option<String>,
    modulename: Option<String>,
    eventtype: String,
    pub(super) timestart: u64,
    course: Option<Course>,
    url: String,
}

#[derive(Clone, Deserialize)]
pub(super) struct Course {
    fullname: String,
}

impl Connection {
    /// Deadlines from Moodle's action timeline only: one or two quick calls.
    /// The month calendars (slow on a fresh session) are read later, by
    /// `classroom_finished`.
    pub(in crate::auth) async fn classroom_timeline(
        &self,
        force: bool,
        context: &Context,
    ) -> AuthResult<ClassroomTimeline> {
        if force {
            self.memo.lock().unwrap().clear_classroom_refresh();
        }
        let key = self.classroom_key.as_deref().ok_or(SESSION_EXPIRED)?;
        let (from, through) = self.semester(context).await?;
        let mut after = 0;
        let mut repeated = HashSet::new();
        let mut deadlines = Vec::new();
        for _ in 0..25 {
            let reply = self
                .classroom_ajax(
                    key,
                    TIMELINE,
                    json!({
                        "timesortfrom": from,
                        "timesortto": through,
                        "aftereventid": after,
                        "limitnum": PAGE_SIZE,
                        "limittononsuspendedevents": true,
                    }),
                    context,
                )
                .await?;
            let page = calendar_page(reply)?;
            let complete = page.events.len() < PAGE_SIZE;
            for event in page.events {
                after = event.id;
                if !repeated.insert(event.id) {
                    return Err("Classroom repeated a page of deadlines. Please retry.".into());
                }
                if (from..=through).contains(&event.timestart)
                    && let Some(deadline) = event.deadline(&self.origin)
                {
                    deadlines.push(deadline);
                }
            }
            if complete {
                deadlines.sort_by_key(|item| (item.due_at, item.id));
                return Ok(ClassroomTimeline {
                    deadlines,
                    from,
                    through,
                    refreshed_at: timestamp()?,
                });
            }
        }
        Err(
            "Classroom returned too many timeline entries. Open Classroom to see all deadlines."
                .into(),
        )
    }

    /// The month calendars of the semester window, from memory when fresh.
    /// A month Moodle did not answer is `None`.
    pub(super) async fn semester_months(
        &self,
        (from, through): (u64, u64),
        context: &Context,
    ) -> AuthResult<Vec<Option<Vec<CalendarEvent>>>> {
        let remembered = || {
            let memo = self.memo.lock().unwrap();
            memo.months
                .as_ref()
                .filter(|(at, range, _)| {
                    *range == (from, through) && fresh(*at, Instant::now(), PAGE_TTL)
                })
                .map(|(_, _, months)| months.clone())
        };
        if let Some(months) = remembered() {
            return Ok(months);
        }
        let _guard = context.race(self.inflight_months.lock()).await?;
        if let Some(months) = remembered() {
            return Ok(months);
        }
        let courses: Vec<u64> = self
            .classroom_course_list(context)
            .await?
            .iter()
            .map(|course| course.id)
            .collect();
        let months = months_between(from, through);
        // On the calendar session when it signed in, else on this one.
        let helper = match &self.calendar {
            Some(calendar) => context.race(calendar.clone()).await?,
            None => None,
        };
        let fetched = match helper {
            Some(helper) => match helper.month_views(&months, &courses, context).await {
                Ok(fetched) => fetched,
                // Its session ending is not this one's: ask here instead.
                Err(_) => self.month_views(&months, &courses, context).await?,
            },
            None => self.month_views(&months, &courses, context).await?,
        };
        if fetched.iter().all(Option::is_some) {
            self.memo.lock().unwrap().months =
                Some((Instant::now(), (from, through), fetched.clone()));
        }
        Ok(fetched)
    }

    /// The month calendars of these courses, asked on this session.
    async fn month_views(
        &self,
        months: &[(i64, u32)],
        courses: &[u64],
        context: &Context,
    ) -> AuthResult<Vec<Option<Vec<CalendarEvent>>>> {
        let key = self.classroom_key.as_deref().ok_or(SESSION_EXPIRED)?;
        month_calendars(months.to_vec(), courses, context, |args| {
            self.classroom_ajax_calls(key, MONTH, args, context)
        })
        .await
    }
}

/// Every (year, month) in Jakarta time from `from` to `through`, a year at most.
fn months_between(from: u64, through: u64) -> Vec<(i64, u32)> {
    let month_of = |time: u64| {
        let days = ((time + WIB_OFFSET) / DAY) as i64;
        // Civil-from-days (Howard Hinnant's algorithm).
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = yoe + era * 400 + i64::from(month <= 2);
        (year, month)
    };
    let (mut year, mut month) = month_of(from);
    let last = month_of(through);
    let mut months = vec![(year, month)];
    while (year, month) < last && months.len() < 12 {
        month += 1;
        if month > 12 {
            month = 1;
            year += 1;
        }
        months.push((year, month));
    }
    months
}

/// The calendar events of each month, from every course's own month view. A
/// month is `None` unless every course answered for it.
async fn month_calendars<Fut>(
    months: Vec<(i64, u32)>,
    courses: &[u64],
    context: &Context,
    request: impl Fn(Vec<Value>) -> Fut,
) -> AuthResult<Vec<Option<Vec<CalendarEvent>>>>
where
    Fut: Future<Output = AuthResult<Value>>,
{
    // Each course's own month view. The site-wide view lists the same course
    // events, but on a fresh session Classroom spends seconds building it.
    let courses = if courses.is_empty() {
        &[1][..]
    } else {
        courses
    };
    let (owners, args): (Vec<usize>, Vec<Value>) = months
        .iter()
        .enumerate()
        .flat_map(|(index, (year, month))| {
            courses.iter().map(move |course| {
                (
                    index,
                    json!({
                        "year": year, "month": month, "courseid": course, "categoryid": 0,
                        "includenavigation": false, "mini": true, "day": 1,
                    }),
                )
            })
        })
        .unzip();
    // Nothing else asks for the calendars, and on a fresh session the first
    // ones can take too long, so a failed batch gets a second try.
    let answers = batch_answers(args, context, request, month_events, true).await?;
    let mut calendars: Vec<Option<Vec<CalendarEvent>>> = vec![Some(Vec::new()); months.len()];
    for (index, answer) in owners.into_iter().zip(answers) {
        // A month is known only when every course answered for it.
        match (calendars[index].as_mut(), answer) {
            (Some(all), Some(events)) => {
                for event in events {
                    if !all.iter().any(|seen| seen.id == event.id) {
                        all.push(event);
                    }
                }
            }
            _ => calendars[index] = None,
        }
    }
    Ok(calendars)
}

fn calendar_page(reply: Value) -> AuthResult<CalendarPage> {
    serde_json::from_value(ajax_result(reply)?)
        .map_err(|_| "Classroom returned an invalid deadline timeline.".into())
}

/// Every event in a month view, across its weeks and days.
fn month_events(reply: Value) -> AuthResult<Vec<CalendarEvent>> {
    let data = ajax_result(reply)?;
    Ok(data
        .get("weeks")
        .and_then(Value::as_array)
        .ok_or("Classroom returned an invalid month calendar.")?
        .iter()
        .flat_map(|week| {
            week.get("days")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .flat_map(|day| {
            day.get("events")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .filter_map(|event| serde_json::from_value(event.clone()).ok())
        .collect())
}

impl CalendarEvent {
    /// A student-facing deadline with a canonical Classroom link, or None
    /// for openings, teacher-only events and links that leave Classroom.
    pub(super) fn deadline(self, origin: &Url) -> Option<Deadline> {
        let module = self.modulename.as_deref()?;
        if module.is_empty() || !module.bytes().all(|b| b.is_ascii_lowercase()) {
            return None;
        }
        if !matches!(
            self.eventtype.as_str(),
            "due" | "close" | "submissionend" | "expectcompletionon"
        ) {
            return None;
        }
        let url = origin.join(&self.url).ok()?;
        if url.origin() != origin.origin() || url.path() != format!("/mod/{module}/view.php") {
            return None;
        }
        let module_id = url
            .query_pairs()
            .find(|(key, _)| key == "id")?
            .1
            .parse::<u64>()
            .ok()
            .filter(|id| *id > 0)?;
        let kind = Kind::of(module);
        let mut title = plain_text(self.activityname.as_deref().unwrap_or(&self.name));
        if title.is_empty() {
            title = "Classroom activity".into();
        }
        let course = self.course.map(|course| course_name(&course.fullname));
        Some(Deadline {
            id: self.id,
            title,
            course: course
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| "Classroom".into()),
            due_at: self.timestart,
            url: origin
                .join(&format!("/mod/{module}/view.php?id={module_id}"))
                .ok()?
                .into(),
            kind,
            submission: if matches!(kind, Kind::Assign | Kind::Quiz) {
                Submission::Unknown
            } else {
                Submission::NotApplicable
            },
            undated: false,
            dateless: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::stand_in;
    use super::super::{
        requests::MAX_AJAX_BATCH,
        testing::{calendar_month, context, exception, origin},
    };
    use super::*;
    use std::{
        sync::{Arc, Mutex},
        time::Duration,
    };

    fn event(module: &str, kind: &str, url: &str) -> CalendarEvent {
        serde_json::from_value(json!({
            "id": 10, "name": "A &amp; B", "modulename": module, "eventtype": kind,
            "timestart": 123, "url": url
        }))
        .unwrap()
    }

    #[test]
    fn deadlines_keep_student_due_dates_with_canonical_links() {
        let mut page = calendar_page(json!([{"error": false, "data": {"events": [{
            "id": 10, "name": "Submission due", "activityname": "A &amp; B",
            "modulename": "assign", "eventtype": "due", "timestart": 123,
            "course": {"fullname": "Engineering"},
            "url": "https://classroom.its.ac.id/mod/assign/view.php?id=45&unexpected=value"
        }]}}]))
        .ok()
        .unwrap();
        let mut teacher = page.events.pop().unwrap();
        teacher.eventtype = "gradingdue".into();
        assert!(teacher.deadline(&origin()).is_none());

        assert!(
            event(
                "assign",
                "due",
                "https://example.org/mod/assign/view.php?id=45"
            )
            .deadline(&origin())
            .is_none()
        );
        let assignment = event(
            "assign",
            "due",
            "/mod/assign/view.php?id=45&unexpected=value",
        )
        .deadline(&origin())
        .unwrap();
        assert_eq!(assignment.title, "A & B");
        assert_eq!(
            assignment.url,
            "https://classroom.its.ac.id/mod/assign/view.php?id=45"
        );
        assert_eq!(assignment.due_at, 123);
        assert_eq!(assignment.submission, Submission::Unknown);
    }

    #[test]
    fn other_activity_kinds_are_deadlines_when_they_close() {
        let quiz = event("quiz", "close", "/mod/quiz/view.php?id=7")
            .deadline(&origin())
            .unwrap();
        assert_eq!(quiz.kind, Kind::Quiz);
        assert_eq!(quiz.submission, Submission::Unknown);
        assert!(
            event("quiz", "open", "/mod/quiz/view.php?id=7")
                .deadline(&origin())
                .is_none()
        );
        // The link must match the module it claims to be.
        assert!(
            event("quiz", "close", "/mod/assign/view.php?id=7")
                .deadline(&origin())
                .is_none()
        );
        assert!(
            event("../x", "due", "/mod/../x/view.php?id=7")
                .deadline(&origin())
                .is_none()
        );
    }

    #[test]
    fn moodle_login_errors_are_distinct_from_empty_timelines() {
        assert!(
            calendar_page(json!([{"error": true, "exception": {"errorcode": "invalidsesskey"}}]))
                .is_err_and(|error| error == SESSION_EXPIRED)
        );
        assert!(
            calendar_page(json!([{"error": false, "data": {"events": []}}]))
                .is_ok_and(|page| page.events.is_empty())
        );
    }

    #[test]
    fn month_view_events_are_collected_across_days() {
        let reply = json!([{"error": false, "data": {"weeks": [
            {"days": [{"events": []}, {"events": [{
                "id": 3, "name": "Quiz closes", "modulename": "quiz", "eventtype": "close",
                "timestart": 50, "url": "/mod/quiz/view.php?id=9"
            }]}]},
            {"days": [{"events": [{"id": 4, "name": "broken"}]}]}
        ]}}]);
        let events = month_events(reply).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, 3);
        assert!(
            month_events(
                json!([{"error": true, "exception": {"errorcode": "servicenotavailable"}}])
            )
            .is_err()
        );
    }

    #[tokio::test]
    async fn finished_work_reads_the_window_in_one_batch() {
        let context = Context::new(tokio_util::sync::CancellationToken::new());
        let requests = std::cell::RefCell::new(Vec::new());
        let calendars = month_calendars(vec![(2026, 12), (2027, 1)], &[], &context, |args| {
            requests.borrow_mut().push(args);
            std::future::ready(Ok(json!([calendar_month(1), calendar_month(2)])))
        })
        .await
        .unwrap();
        let requests = requests.into_inner();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0][0]["month"], 12);
        assert_eq!(requests[0][1]["year"], 2027);
        assert_eq!(calendars[0].as_ref().unwrap()[0].id, 1);
        assert_eq!(calendars[1].as_ref().unwrap()[0].id, 2);
    }

    #[tokio::test]
    async fn course_calendars_merge_into_months() {
        let context = Context::new(tokio_util::sync::CancellationToken::new());
        let requests = std::cell::RefCell::new(Vec::new());
        let calendars = month_calendars(vec![(2027, 1), (2027, 2)], &[7, 8], &context, |args| {
            let asked: Vec<(u64, u64)> = args
                .iter()
                .map(|arg| (arg["month"].as_u64().unwrap(), arg["courseid"].as_u64().unwrap()))
                .collect();
            let reply = match asked.as_slice() {
                // January: both courses list event 1 (a site event), course 8
                // adds event 2. February: course 8 fails, also on retry.
                [(1, 7), (1, 8), (2, 7), (2, 8)] => Ok(json!([
                    calendar_month(1),
                    {"error": false, "data": {"weeks": [{"days": [{"events": [
                        {"id": 1, "name": "Quiz", "eventtype": "close", "timestart": 1, "url": "/mod/quiz/view.php?id=4"},
                        {"id": 2, "name": "Quiz", "eventtype": "close", "timestart": 2, "url": "/mod/quiz/view.php?id=5"}
                    ]}]}]}},
                    calendar_month(3),
                    {"error": true}
                ])),
                [(2, 8)] => Err("Calendar is unavailable.".into()),
                _ => panic!("Unexpected calendar request: {asked:?}"),
            };
            requests.borrow_mut().push(asked);
            std::future::ready(reply)
        })
        .await
        .unwrap();
        assert_eq!(requests.into_inner().len(), 2);
        let january: Vec<u64> = calendars[0]
            .as_ref()
            .unwrap()
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(january, vec![1, 2]);
        assert!(calendars[1].is_none());
    }

    #[tokio::test]
    async fn batch_fallback_retries_only_the_failed_and_missing_months() {
        let context = Context::new(tokio_util::sync::CancellationToken::new());
        let requests = std::cell::RefCell::new(Vec::new());
        let calendars = month_calendars(
            vec![(2027, 1), (2027, 2), (2027, 3)],
            &[],
            &context,
            |args| {
                let months: Vec<_> = args
                    .iter()
                    .map(|arg| arg["month"].as_u64().unwrap())
                    .collect();
                let reply = match months.as_slice() {
                    [1, 2, 3] => Ok(json!([calendar_month(1), {"error": true}])),
                    [2, 3] => Ok(json!([calendar_month(2), {"error": true}])),
                    _ => panic!("Unexpected calendar request: {months:?}"),
                };
                requests.borrow_mut().push(months);
                std::future::ready(reply)
            },
        )
        .await
        .unwrap();
        assert_eq!(requests.into_inner(), vec![vec![1, 2, 3], vec![2, 3]]);
        assert_eq!(calendars[0].as_ref().unwrap()[0].id, 1);
        assert_eq!(calendars[1].as_ref().unwrap()[0].id, 2);
        assert!(calendars[2].is_none());
    }

    #[tokio::test]
    async fn expired_batch_does_not_start_fallback_requests() {
        let context = Context::new(tokio_util::sync::CancellationToken::new());
        let calendars = month_calendars(vec![(2027, 1), (2027, 2)], &[], &context, |args| {
            assert_eq!(args.len(), 2);
            std::future::ready(Ok(json!([{
                "error": true, "exception": {"errorcode": "servicerequireslogin"}
            }])))
        })
        .await;
        assert!(calendars.is_err_and(|e| e == SESSION_EXPIRED));
    }

    #[tokio::test]
    async fn a_failed_calendar_batch_gets_a_second_try() {
        let requests = std::cell::Cell::new(0);
        let calendars = month_calendars(vec![(2027, 1), (2027, 2)], &[], &context(), |args| {
            assert_eq!(args.len(), 2);
            requests.set(requests.get() + 1);
            std::future::ready(match requests.get() {
                1 => Err("Classroom is unavailable.".into()),
                _ => Ok(json!([calendar_month(1), calendar_month(2)])),
            })
        })
        .await
        .unwrap();
        assert_eq!(requests.get(), 2);
        assert!(calendars.iter().all(Option::is_some));
    }

    #[tokio::test]
    async fn months_keep_their_own_events_when_one_call_fails() {
        let sizes = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&sizes);
        let server = stand_in::serve(move |_, body, stream| {
            // Each month view has one event, numbered by its month and course.
            let calls: Vec<Value> = serde_json::from_str(body).unwrap();
            let mut replies = Vec::new();
            for call in &calls {
                let id = |key: &str| call["args"][key].as_u64().unwrap();
                let id = id("month") * 100 + id("courseid");
                if id == 105 && calls.len() == MAX_AJAX_BATCH {
                    replies.push(exception());
                    break;
                }
                replies.push(calendar_month(id));
            }
            log.lock().unwrap().push(calls.len());
            stand_in::reply(stream, "200 OK", &json!(replies).to_string());
        });
        let months: Vec<(i64, u32)> = (1..=6).map(|month| (2027, month)).collect();
        let courses: Vec<u64> = (1..=10).collect();
        let calendars = stand_in::classroom(server, Duration::from_secs(20))
            .month_views(&months, &courses, &context())
            .await
            .unwrap();
        for (month, events) in (1..).zip(calendars) {
            let mut ids: Vec<u64> = events.unwrap().iter().map(|event| event.id).collect();
            ids.sort_unstable();
            let own: Vec<u64> = courses.iter().map(|course| month * 100 + course).collect();
            assert_eq!(ids, own);
        }
        // Sixty calls, then the one that failed and the nineteen after it.
        let mut sizes = sizes.lock().unwrap().clone();
        sizes[..3].sort_unstable();
        assert_eq!(sizes, [12, 24, 24, 20]);
    }

    #[test]
    fn months_cover_the_window_in_jakarta_time() {
        // 2026-11-18 00:00 WIB to 2026-12-30 23:59 WIB.
        let from = 1_794_934_800;
        let through = from + 43 * DAY - 1;
        assert_eq!(months_between(from, through), vec![(2026, 11), (2026, 12)]);
        // 2026-12-31 17:00 UTC is already January in Jakarta.
        assert_eq!(
            months_between(1_798_736_400, 1_798_736_400),
            vec![(2027, 1)]
        );
        // An even semester, January to July, with the weeks ahead of its end.
        let january = 1_769_274_000;
        let months = months_between(january, january + 189 * DAY);
        assert_eq!(months.first(), Some(&(2026, 1)));
        assert_eq!(months.last(), Some(&(2026, 8)));
        assert_eq!(months.len(), 8);
    }
}
