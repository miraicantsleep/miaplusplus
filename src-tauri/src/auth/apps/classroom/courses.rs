//! The student's courses: the list, the semester they make up, what each one
//! contains and what changed in it.
use super::super::{AuthResult, Connection, Context, fresh};
use super::{
    DAY, PAGE_TTL, SESSION_EXPIRED, WIB_OFFSET,
    requests::{ajax_result, batch_answers},
    text::{course_name, id_text, module_id, plain_text},
    timestamp,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Instant,
};
use tauri::Url;

pub(in crate::auth::apps) const COURSES: &str =
    "core_course_get_enrolled_courses_by_timeline_classification";
/// Most courses checked for assignments and announcements in one refresh.
const ANNOUNCEMENT_COURSES: usize = 12;
/// Moodle's own record of what changed in a course since a time.
pub(super) const UPDATES: &str = "core_course_get_updates_since";
/// A course's sections and activities, in order, whatever its layout.
const COURSE_STATE: &str = "core_courseformat_get_state";

/// The module ids in a `core_course_get_updates_since` reply, or only those
/// with an update in `area`.
fn updated_modules(data: &Value, area: Option<&str>) -> HashSet<u64> {
    data.pointer("/instances")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("contextlevel").and_then(Value::as_str) == Some("module"))
        .filter(|item| {
            area.is_none_or(|area| {
                item.get("updates")
                    .and_then(Value::as_array)
                    .is_some_and(|updates| {
                        updates
                            .iter()
                            .any(|update| update.get("name").and_then(Value::as_str) == Some(area))
                    })
            })
        })
        .filter_map(|item| item.get("id")?.as_u64())
        .collect()
}

/// One enrolled Classroom course, with the names MIA's timetable can be
/// matched against and a link to its course page.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomCourse {
    pub(super) id: u64,
    pub(super) name: String,
    short_name: Option<String>,
    id_number: Option<String>,
    pub(super) url: String,
    /// Moodle's course start and end, as Unix times, when set.
    #[serde(skip)]
    pub(super) start: Option<u64>,
    #[serde(skip)]
    end: Option<u64>,
}

pub(in crate::auth::apps) fn courses_args() -> Value {
    json!({ "classification": "inprogress", "limit": 0, "offset": 0, "sort": "fullname" })
}

pub(in crate::auth::apps) fn parse_courses_reply(
    reply: &Value,
    origin: &Url,
) -> Option<Vec<ClassroomCourse>> {
    let data = ajax_result(reply.clone()).ok()?;
    Some(enrolled_courses(&data, origin))
}

impl Connection {
    /// The current semester, from Moodle's dates for the in-progress courses.
    pub(super) async fn semester(&self, context: &Context) -> AuthResult<(u64, u64)> {
        let now = timestamp()?;
        let courses = self.classroom_course_list(context).await?;
        Ok(semester_window(&courses, now))
    }

    /// Each course's format state (its sections and activities), from
    /// memory when fresh, else from one batched call. Submissions,
    /// announcements and materials share it, so a refresh asks once.
    pub(super) async fn course_states(
        &self,
        courses: &[u64],
        context: &Context,
    ) -> AuthResult<HashMap<u64, Arc<Value>>> {
        let remembered = |found: &mut HashMap<u64, Arc<Value>>| {
            let memo = self.memo.lock().unwrap();
            let now = Instant::now();
            courses
                .iter()
                .copied()
                .filter(|id| match memo.states.get(id) {
                    Some((at, state)) if fresh(*at, now, PAGE_TTL) => {
                        found.insert(*id, Arc::clone(state));
                        false
                    }
                    _ => true,
                })
                .collect::<Vec<u64>>()
        };
        let mut found = HashMap::new();
        if remembered(&mut found).is_empty() {
            return Ok(found);
        }
        let _guard = context.race(self.inflight_states.lock()).await?;
        let missing = remembered(&mut found);
        if missing.is_empty() {
            return Ok(found);
        }
        let key = self.classroom_key.as_deref().ok_or(SESSION_EXPIRED)?;
        let args = missing.iter().map(|id| json!({ "courseid": id })).collect();
        // A failed batch is not repeated: each stage of a refresh asks for
        // these, which is enough when Classroom is down.
        let states = batch_answers(
            args,
            context,
            |args| self.classroom_ajax_calls(key, COURSE_STATE, args, context),
            format_state,
            false,
        )
        .await?;
        let mut memo = self.memo.lock().unwrap();
        for (id, state) in missing.into_iter().zip(states) {
            // One course failing should not hide the others.
            let Some(state) = state else { continue };
            memo.states.insert(id, (Instant::now(), Arc::clone(&state)));
            found.insert(id, state);
        }
        Ok(found)
    }

    /// The student's in-progress courses, kept for a few minutes.
    pub(in crate::auth) async fn classroom_course_list(
        &self,
        context: &Context,
    ) -> AuthResult<Vec<ClassroomCourse>> {
        if let Some((at, courses)) = &self.memo.lock().unwrap().courses
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(courses.clone());
        }
        let _guard = context.race(self.inflight_courses.lock()).await?;
        if let Some((at, courses)) = &self.memo.lock().unwrap().courses
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(courses.clone());
        }
        let key = self.classroom_key.as_deref().ok_or(SESSION_EXPIRED)?;
        let reply = self
            .classroom_ajax(key, COURSES, courses_args(), context)
            .await?;
        let courses = enrolled_courses(&ajax_result(reply)?, &self.origin);
        self.memo.lock().unwrap().courses = Some((Instant::now(), courses.clone()));
        Ok(courses)
    }

    /// The courses checked for assignments and announcements, as id and name.
    pub(super) async fn checked_courses(
        &self,
        context: &Context,
    ) -> AuthResult<Vec<(u64, String)>> {
        let courses = self.classroom_course_list(context).await?;
        Ok(courses_to_check(courses, timestamp()?)
            .into_iter()
            .map(|course| (course.id, course.name))
            .collect())
    }

    /// What Moodle says changed in each course since the given time, as the
    /// module ids it lists, in one batched call: any change, or only changes
    /// in `area` ("discussions"). A course is missing when Moodle did not
    /// answer for it.
    pub(super) async fn course_changes(
        &self,
        asks: &[(u64, u64)],
        area: Option<&str>,
        context: &Context,
    ) -> AuthResult<HashMap<u64, HashSet<u64>>> {
        if asks.is_empty() {
            return Ok(HashMap::new());
        }
        let key = self.classroom_key.as_deref().ok_or(SESSION_EXPIRED)?;
        let args = asks
            .iter()
            .map(|(course, since)| match area {
                Some(area) => json!({ "courseid": course, "since": since, "filter": [area] }),
                None => json!({ "courseid": course, "since": since }),
            })
            .collect();
        let replies = match self.classroom_ajax_calls(key, UPDATES, args, context).await {
            Ok(Value::Array(replies)) => replies,
            Ok(_) => return Ok(HashMap::new()),
            Err(error) if error == SESSION_EXPIRED => return Err(error),
            // Without an answer every forum is read as before.
            Err(_) => return Ok(HashMap::new()),
        };
        let mut changes = HashMap::new();
        for ((course, _), reply) in asks.iter().zip(replies) {
            match ajax_result(reply) {
                Ok(data) => {
                    changes.insert(*course, updated_modules(&data, area));
                }
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) => {}
            }
        }
        Ok(changes)
    }
}

impl ClassroomCourse {
    /// The course's start and end, when `now` is between them.
    fn running(&self, now: u64) -> Option<(u64, u64)> {
        let (start, end) = (self.start?, self.end?);
        (start..=end).contains(&now).then_some((start, end))
    }
}

/// The courses looked at for assignments and announcements, the ones running
/// today first. A course without an end date stays in Classroom's list for
/// years, and must not push out this semester's.
fn courses_to_check(mut courses: Vec<ClassroomCourse>, now: u64) -> Vec<ClassroomCourse> {
    courses.sort_by_key(|course| course.running(now).is_none());
    courses.truncate(ANNOUNCEMENT_COURSES);
    courses
}

/// Courses from Moodle's enrolled-courses reply, once each, skipping the
/// site course (id 1).
pub(super) fn enrolled_courses(result: &Value, origin: &Url) -> Vec<ClassroomCourse> {
    let mut seen = HashSet::new();
    let text = |course: &Value, key: &str| {
        course
            .get(key)
            .and_then(Value::as_str)
            .map(plain_text)
            .filter(|value| !value.is_empty())
    };
    result
        .pointer("/courses")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|course| {
            let id = course.get("id")?.as_u64().filter(|id| *id > 1)?;
            let name = course_name(&text(course, "fullname")?);
            let mut url = origin.clone();
            url.set_path("/course/view.php");
            url.set_query(Some(&format!("id={id}")));
            let date = |key: &str| course.get(key)?.as_u64().filter(|time| *time > 0);
            seen.insert(id).then(|| ClassroomCourse {
                id,
                name,
                short_name: text(course, "shortname"),
                id_number: text(course, "idnumber"),
                url: url.to_string(),
                start: date("startdate"),
                end: date("enddate"),
            })
        })
        .collect()
}

/// The deadline window: the past 14 days to the next 6 weeks, from midnight
/// in Jakarta time.
pub(super) fn window(now: u64) -> (u64, u64) {
    let midnight = ((now + WIB_OFFSET) / DAY * DAY).saturating_sub(WIB_OFFSET);
    (midnight.saturating_sub(14 * DAY), midnight + 43 * DAY - 1)
}

/// The current semester as Moodle dates it: the earliest start to the latest
/// end of the in-progress courses running now, from midnight in Jakarta
/// time. Courses without dates, or dates that make no sense, fall back to
/// the short window.
fn semester_window(courses: &[ClassroomCourse], now: u64) -> (u64, u64) {
    let running: Vec<(u64, u64)> = courses
        .iter()
        .filter_map(|course| course.running(now))
        .collect();
    let (short_from, short_through) = window(now);
    let (Some(start), Some(end)) = (
        running.iter().map(|(start, _)| *start).min(),
        running.iter().map(|(_, end)| *end).max(),
    ) else {
        return (short_from, short_through);
    };
    // A semester is months, not years: odd dates use the short window.
    if end - start > 240 * DAY {
        return (short_from, short_through);
    }
    let midnight = ((start + WIB_OFFSET) / DAY * DAY).saturating_sub(WIB_OFFSET);
    (midnight.min(short_from), end.max(short_through))
}

/// A course's format state, which Moodle sends as JSON inside a string.
fn format_state(reply: Value) -> AuthResult<Arc<Value>> {
    ajax_result(reply)?
        .as_str()
        .and_then(|text| serde_json::from_str(text).ok())
        .map(Arc::new)
        .ok_or("Classroom returned an invalid response.".into())
}

/// The activities a student can open in a course's format state, in course
/// order, as (module id, Moodle module name, display name, link path).
pub(super) fn open_activities(state: &Value, origin: &Url) -> Vec<(u64, String, String, String)> {
    let modules: HashMap<String, &Value> = state
        .get("cm")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|module| Some((id_text(module.get("id")?)?, module)))
        .collect();
    state
        .get("section")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|section| section.get("visible").and_then(Value::as_bool) != Some(false))
        .flat_map(|section| {
            section
                .get("cmlist")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .filter_map(|id| modules.get(&id_text(id)?))
        .filter(|module| module.get("uservisible").and_then(Value::as_bool) == Some(true))
        .filter_map(|module| {
            let kind = module.get("module")?.as_str()?;
            let url = Url::parse(module.get("url")?.as_str()?).ok()?;
            if url.origin() != origin.origin() || url.path() != format!("/mod/{kind}/view.php") {
                return None;
            }
            let id = module_id(&url).filter(|id| *id > 0)?;
            let name = plain_text(module.get("name")?.as_str()?);
            Some((
                id,
                kind.to_owned(),
                name,
                format!("/mod/{kind}/view.php?id={id}"),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::super::stand_in;
    use super::super::{
        announcements::forum_module,
        testing::{classroom, context, courses_asked, exception, origin},
    };
    use super::*;
    use std::{sync::Mutex, time::Duration};

    #[tokio::test]
    async fn courses_left_without_an_answer_are_asked_again_together() {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&asked);
        let server = stand_in::serve(move |_, body, stream| {
            let courses = courses_asked(body);
            let mut replies: Vec<Value> = courses
                .iter()
                .take_while(|course| **course != 2)
                .map(|_| json!({ "error": false, "data": "{}" }))
                .collect();
            replies.push(exception());
            log.lock().unwrap().push(courses);
            stand_in::reply(stream, "200 OK", &json!(replies).to_string());
        });
        let connection = stand_in::classroom(server, Duration::from_secs(20));
        let states = connection
            .course_states(&[1, 2, 3, 4], &context())
            .await
            .unwrap();
        let read: HashSet<u64> = states.into_keys().collect();
        assert_eq!(read, HashSet::from([1, 3, 4]));
        // The course Moodle fails on goes last, where it stops no other.
        assert_eq!(*asked.lock().unwrap(), [vec![1, 2, 3, 4], vec![3, 4, 2]]);
        // What was read is remembered.
        let states = connection.course_states(&[4, 1], &context()).await.unwrap();
        assert_eq!(states.len(), 2);
        assert_eq!(asked.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn outlines_are_asked_for_once_when_classroom_is_down() {
        let (connection, asked) = classroom(|_| ("500 Internal Server Error", "".into()));
        let states = connection.course_states(&[1, 2], &context()).await;
        assert_eq!(
            states,
            Err("Classroom is unavailable. Please try again.".into())
        );
        assert_eq!(asked.lock().unwrap().len(), 1);
    }

    #[test]
    fn updates_since_lists_changed_modules() {
        // The shape Classroom returns for core_course_get_updates_since.
        let data = json!({ "instances": [
            { "contextlevel": "module", "id": 71, "updates": [
                { "name": "configuration", "timeupdated": 1_794_203_639 }
            ]},
            { "contextlevel": "module", "id": 72, "updates": [
                { "name": "discussions", "itemids": [27608] }
            ]},
            { "contextlevel": "course", "id": 9, "updates": [] }
        ], "warnings": [] });
        assert_eq!(updated_modules(&data, None), HashSet::from([71, 72]));
        assert_eq!(
            updated_modules(&data, Some("discussions")),
            HashSet::from([72])
        );
        assert!(updated_modules(&json!({}), None).is_empty());
        assert_eq!(forum_module("/mod/forum/view.php?id=72"), Some(72));
        assert_eq!(forum_module("/mod/forum/view.php"), None);
    }

    #[test]
    fn the_semester_comes_from_moodle_course_dates() {
        // Courses run 15 Aug 2026 07:00 WIB to 22 Jan 2027 06:59 WIB, as
        // Classroom dates them; today is Wednesday 2 December 2026.
        let start = 1_786_752_000;
        let end = 1_800_575_999;
        let now = 1_796_180_400;
        let reply = json!({ "courses": [
            { "id": 12, "fullname": "A", "startdate": start, "enddate": end },
            { "id": 13, "fullname": "B", "startdate": start + 3_600, "enddate": end - 3_600 },
            // An old course still listed as in progress does not stretch it.
            { "id": 14, "fullname": "C", "startdate": 1_700_000_000, "enddate": 1_710_000_000 },
            { "id": 15, "fullname": "No dates", "startdate": 0, "enddate": 0 }
        ]});
        let courses = enrolled_courses(&reply, &origin());
        let (from, through) = semester_window(&courses, now);
        // From midnight WIB on the first day, through the latest end.
        assert_eq!(from, start - 7 * 3_600);
        assert_eq!(through, end);
        // No usable dates: the short window.
        assert_eq!(semester_window(&courses[3..], now), window(now));
        assert_eq!(semester_window(&[], now), window(now));
        // A "semester" of years is not trusted.
        let odd = json!({ "courses": [
            { "id": 16, "fullname": "Odd", "startdate": 1_600_000_000, "enddate": 1_900_000_000 }
        ]});
        assert_eq!(
            semester_window(&enrolled_courses(&odd, &origin()), now),
            window(now)
        );
    }

    #[test]
    fn courses_running_today_are_checked_before_older_ones() {
        let now = 1_796_180_400;
        let course = |id: u64, start: u64, end: u64| json!({ "id": id, "fullname": "A", "startdate": start, "enddate": end });
        let old = (10..25).map(|id| course(id, now - 900 * DAY, 0));
        let running = (30..34).map(|id| course(id, now - 90 * DAY, now + 30 * DAY));
        let reply = json!({ "courses": old.chain(running).collect::<Vec<Value>>() });
        let checked: Vec<u64> = courses_to_check(enrolled_courses(&reply, &origin()), now)
            .iter()
            .map(|course| course.id)
            .collect();
        assert_eq!(checked, (30..34).chain(10..18).collect::<Vec<_>>());
    }

    #[test]
    fn enrolled_courses_keep_names_and_links_once() {
        let reply = json!({ "courses": [
            { "id": 1, "fullname": "Site" },
            { "id": 12, "fullname": "Rekayasa Perangkat Lunak (A)", "shortname": "EF234301-A", "idnumber": "" },
            { "id": 12, "fullname": "Rekayasa Perangkat Lunak (A)" },
            { "id": 13, "fullname": "<b>Jaringan</b> Komputer" },
            { "id": 14 }
        ]});
        let courses = enrolled_courses(&reply, &origin());
        assert_eq!(courses.len(), 2);
        assert_eq!(courses[0].id, 12);
        assert_eq!(courses[0].short_name.as_deref(), Some("EF234301-A"));
        assert_eq!(courses[0].id_number, None);
        assert!(courses[0].url.ends_with("/course/view.php?id=12"));
        assert_eq!(courses[0].name, "Rekayasa Perangkat Lunak (A)");
        assert_eq!(courses[1].name, "Jaringan Komputer");
    }

    #[test]
    fn parse_courses_reply_extracts_enrolled_courses_from_batch_element() {
        let ok_reply = json!({
            "error": false,
            "data": {
                "courses": [
                    { "id": 101, "fullname": "Digital Forensic (T)", "shortname": "FD", "startdate": 1700000000 }
                ]
            }
        });
        let courses = parse_courses_reply(&ok_reply, &origin()).unwrap();
        assert_eq!(courses.len(), 1);
        assert_eq!(courses[0].id, 101);
        assert_eq!(courses[0].name, "Digital Forensic (T)");

        let err_reply = json!({ "error": true, "exception": { "errorcode": "unknown" } });
        assert!(parse_courses_reply(&err_reply, &origin()).is_none());
    }
}
