use super::selector;
use super::{
    AuthResult, Connection, Context, Memo, fresh, read_body_with_limit, read_bytes_with_limit,
};
use futures_util::{StreamExt, stream};
use reqwest::{Response, StatusCode, header::LOCATION};
use scraper::{ElementRef, Html, Node};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    future::Future,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use tauri::Url;
use tokio::sync::SemaphorePermit;

pub(in crate::auth) const SESSION_EXPIRED: &str =
    "The Classroom session expired. Reconnect Classroom and try again.";
pub(super) const UNAVAILABLE: &str = "This material is no longer available in Classroom. Your lecturer may have hidden or removed it.";
pub(super) const WEB_PAGE: &str =
    "This material opens as a web page. Use Open in Classroom instead.";
const TIMELINE: &str = "core_calendar_get_action_events_by_timesort";
const MONTH: &str = "core_calendar_get_calendar_monthly_view";
pub(super) const COURSES: &str = "core_course_get_enrolled_courses_by_timeline_classification";
/// Moodle's `CALENDAR_MAX_LIMIT` for `get_action_events_by_timesort` is 50.
const PAGE_SIZE: usize = 50;
const DAY: u64 = 86_400;
const WIB_OFFSET: u64 = 7 * 3_600;
/// Classroom HTML pages in flight at once across overlapping stages.
pub(super) const PAGE_CONCURRENCY: usize = 4;
/// Upper bound on Moodle AJAX calls packed into one `service.php` POST.
const MAX_AJAX_BATCH: usize = 24;
/// How long course pages and the course list are reused.
const PAGE_TTL: Duration = Duration::from_secs(10 * 60);
/// Ids for undated assignments start here, clear of calendar event ids.
const UNDATED_ID_BASE: u64 = 1_000_000_000_000;
/// How long an unsubmitted assignment's status is reused.
const STATUS_TTL: Duration = Duration::from_secs(5 * 60);
/// Most assignment pages read for submission status in one refresh, not
/// counting the ones whose answer is still in memory.
const STATUS_LIMIT: usize = 40;
/// Most courses checked for assignments and announcements in one refresh.
const ANNOUNCEMENT_COURSES: usize = 12;
/// Moodle's own record of what changed in a course since a time.
const UPDATES: &str = "core_course_get_updates_since";
/// A course's sections and activities, in order, whatever its layout.
const COURSE_STATE: &str = "core_courseformat_get_state";
/// A forum page read longer ago than this is read again, whatever Moodle
/// says changed.
const FORUM_MAX_AGE: Duration = Duration::from_secs(30 * 60);
/// Asked from a minute before the last check, for clock differences.
const UPDATES_MARGIN: u64 = 60;
const POSTS_PER_COURSE: usize = 5;
const PAGE_LIMIT: usize = 2 * 1024 * 1024;
const AJAX_LIMIT: usize = 1024 * 1024;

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
struct Deadline {
    id: u64,
    title: String,
    course: String,
    due_at: u64,
    url: String,
    kind: Kind,
    submission: Submission,
    /// Classroom gives no due date; due at the end of the week it opened.
    undated: bool,
    /// Undated, and Moodle shows no opening date either: there is no date
    /// to show, so `due_at` means nothing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    dateless: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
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

/// What Classroom says about the student's own submission. Only
/// assignments have one; other kinds are `NotApplicable`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Submission {
    Submitted,
    Draft,
    NotSubmitted,
    NothingToSubmit,
    Unknown,
    NotApplicable,
}

#[derive(Deserialize)]
struct CalendarPage {
    events: Vec<CalendarEvent>,
}

#[derive(Clone, Deserialize)]
pub(super) struct CalendarEvent {
    id: u64,
    name: String,
    activityname: Option<String>,
    modulename: Option<String>,
    eventtype: String,
    timestart: u64,
    course: Option<Course>,
    url: String,
}

#[derive(Clone, Deserialize)]
struct Course {
    fullname: String,
}

/// A dated assignment the frontend already shows.
#[derive(Deserialize)]
pub struct KnownAssignment {
    id: u64,
    url: String,
}

/// An activity page that says whether the student is done: an assignment's
/// submission status, or a quiz's finished attempts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct StatusPage {
    module: u64,
    quiz: bool,
}

impl StatusPage {
    fn assignment(module: u64) -> Self {
        Self {
            module,
            quiz: false,
        }
    }

    fn path(self) -> String {
        let kind = if self.quiz { "quiz" } else { "assign" };
        format!("/mod/{kind}/view.php?id={}", self.module)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomSubmissions {
    statuses: Vec<SubmissionUpdate>,
    undated: Vec<Deadline>,
    complete: bool,
}

/// Dated work the action timeline hides because it is already done, from
/// the month calendars.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomFinished {
    finished: Vec<Deadline>,
    /// False when a calendar or assignment page could not be read.
    complete: bool,
    /// Older work whose submission status has not been read yet; ask again
    /// with `older` to read it.
    older_pending: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SubmissionUpdate {
    id: u64,
    submission: Submission,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomAnnouncements {
    posts: Vec<Announcement>,
    courses_checked: usize,
    complete: bool,
}

/// A forum page's announcements as last read, kept in memory only.
#[derive(Clone, Debug)]
pub(super) struct ForumCopy {
    /// When the page was read.
    read: Instant,
    /// Unix time Moodle last confirmed it unchanged (or it was read).
    checked: u64,
    posts: Vec<Announcement>,
}

#[cfg(test)]
impl ForumCopy {
    pub(super) fn empty_for_test(read: Instant) -> Self {
        Self {
            read,
            checked: 0,
            posts: Vec::new(),
        }
    }
}

/// Whether a forum's cached copy still holds: read recently, and Moodle
/// answered for its course without listing the forum as changed.
fn forum_unchanged(
    copy: Option<&ForumCopy>,
    now: Instant,
    changed: Option<&HashSet<u64>>,
    module: Option<u64>,
) -> bool {
    let (Some(copy), Some(changed), Some(module)) = (copy, changed, module) else {
        return false;
    };
    fresh(copy.read, now, FORUM_MAX_AGE) && !changed.contains(&module)
}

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

/// Moodle answered for the course and lists no discussion in the forum
/// since it began: the forum is empty, and its page has nothing to read.
fn never_posted(discussions: Option<&HashSet<u64>>, module: Option<u64>) -> bool {
    matches!((discussions, module), (Some(listed), Some(module)) if !listed.contains(&module))
}

/// When each module's settings were last saved, from a
/// `core_course_get_updates_since` reply asked for "configuration".
fn module_times(data: &Value) -> HashMap<u64, u64> {
    data.pointer("/instances")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("contextlevel").and_then(Value::as_str) == Some("module"))
        .filter_map(|item| {
            let time = item
                .get("updates")?
                .as_array()?
                .iter()
                .find(|update| update.get("name").and_then(Value::as_str) == Some("configuration"))?
                .get("timeupdated")?
                .as_u64()?;
            Some((item.get("id")?.as_u64()?, time))
        })
        .collect()
}

/// The module id in a forum link such as `/mod/forum/view.php?id=12`.
fn forum_module(path: &str) -> Option<u64> {
    let url = Url::parse("https://localhost").ok()?.join(path).ok()?;
    module_id(&url)
}

/// One enrolled Classroom course, with the names MIA's timetable can be
/// matched against and a link to its course page.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomCourse {
    id: u64,
    name: String,
    short_name: Option<String>,
    id_number: Option<String>,
    url: String,
    /// Moodle's course start and end, as Unix times, when set.
    #[serde(skip)]
    start: Option<u64>,
    #[serde(skip)]
    end: Option<u64>,
}

/// What lecturers posted for each in-progress course, in course order.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomMaterials {
    courses: Vec<CourseMaterials>,
    /// Every course answered; otherwise some are missing.
    complete: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct CourseMaterials {
    /// Moodle's course start; edits before it are last semester's.
    #[serde(skip)]
    start: u64,
    id: u64,
    /// Classroom gave this course's change times, so a material without
    /// one was last saved before the course started.
    dated: bool,
    name: String,
    url: String,
    sections: Vec<MaterialSection>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct MaterialSection {
    title: String,
    url: Option<String>,
    materials: Vec<Material>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Material {
    id: u64,
    name: String,
    kind: MaterialKind,
    url: String,
    /// The file's type as Classroom's icon names it ("pdf", "powerpoint"),
    /// for files only, when the course page shows it.
    file_type: Option<String>,
    /// When the lecturer last saved it, as a Unix time, if that was after
    /// the course started.
    updated_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum MaterialKind {
    File,
    Folder,
    Link,
    Page,
    Book,
}

impl MaterialKind {
    fn from_module(module: &str) -> Option<Self> {
        Some(match module {
            "resource" => Self::File,
            "folder" => Self::Folder,
            "url" => Self::Link,
            "page" => Self::Page,
            "book" => Self::Book,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Announcement {
    id: u64,
    title: String,
    course: String,
    url: String,
    /// ISO 8601 time from the forum page, when it shows one.
    posted_at: Option<String>,
}

pub(super) fn courses_args() -> Value {
    json!({ "classification": "inprogress", "limit": 0, "offset": 0, "sort": "fullname" })
}

pub(super) fn parse_courses_reply(reply: &Value, origin: &Url) -> Option<Vec<ClassroomCourse>> {
    let data = ajax_result(reply.clone()).ok()?;
    Some(enrolled_courses(&data, origin))
}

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

    async fn classroom_ajax_calls(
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
    pub(super) async fn classroom_ajax_batch(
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
    async fn classroom_page(&self, path: &str, context: &Context) -> AuthResult<String> {
        let _slot = self.page_slot(context).await?;
        self.read_page(path, context).await
    }

    /// Waits for one of the few page reads allowed at the same time.
    async fn page_slot(&self, context: &Context) -> AuthResult<SemaphorePermit<'_>> {
        match self.page_slots.try_acquire() {
            Ok(slot) => Ok(slot),
            Err(_) => context
                .race(self.page_slots.acquire())
                .await?
                .map_err(|_| "Connection cancelled.".into()),
        }
    }

    /// Reads a page for a caller that holds a slot.
    async fn read_page(&self, path: &str, context: &Context) -> AuthResult<String> {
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

    /// Submission status for the dated assignments the student already sees,
    /// plus assignments with no due date found on the course pages. Moodle
    /// serves one request per session at a time, so this reads as few pages
    /// as it can and remembers what it read.
    pub(in crate::auth) async fn classroom_submissions(
        &self,
        known: &[KnownAssignment],
        context: &Context,
    ) -> AuthResult<ClassroomSubmissions> {
        // Dated assignments and quizzes the frontend shows, by module id.
        let dated: Vec<(u64, StatusPage)> = known
            .iter()
            .filter_map(|item| Some((item.id, self.assignment_module(&item.url)?)))
            .collect();
        let known_modules: HashSet<u64> = dated.iter().map(|(_, page)| page.module).collect();
        self.memo.lock().unwrap().forget_submitted(&known_modules);

        // Assignments the timeline does not list, from the courses' format
        // state (one AJAX call, read while the known pages load). Each one's
        // own page says whether it has a due date; the month calendars could
        // say too, but cost seconds, and finished work reads these pages
        // anyway, from the same memory.
        let mut candidates: Vec<(CourseAssignment, String)> = Vec::new();
        let courses = self.checked_courses(context).await?;
        let ids: Vec<u64> = courses.iter().map(|(id, _)| *id).collect();
        let (mut targets, reads) =
            self.status_targets(dated.iter().map(|(_, page)| *page), STATUS_LIMIT);
        let (states, dated_facts) = tokio::join!(
            self.course_states(&ids, context),
            self.assignment_facts(&targets, context),
        );
        let states = states?;
        let mut facts = dated_facts?;
        let courses_read = states.len() == courses.len();
        let mut seen = known_modules.clone();
        for (id, course) in &courses {
            let Some(state) = states.get(id) else {
                continue;
            };
            for item in outline_assignments(state, &self.origin) {
                if seen.insert(item.module) {
                    candidates.push((item, course.clone()));
                }
            }
        }

        // Read newly discovered undated assignments within the remaining
        // budget, the newest first: Moodle numbers modules as they are made.
        let mut discovered: Vec<StatusPage> = candidates
            .iter()
            .map(|(item, _)| StatusPage::assignment(item.module))
            .collect();
        discovered.sort_by_key(|page| std::cmp::Reverse(page.module));
        let (discovered, _) = self.status_targets(discovered, STATUS_LIMIT - reads);
        targets.extend(discovered);
        let extra_targets: Vec<StatusPage> = targets
            .iter()
            .copied()
            .filter(|page| !facts.contains_key(&page.module))
            .collect();
        if !extra_targets.is_empty() {
            facts.extend(self.assignment_facts(&extra_targets, context).await?);
        }
        let complete = courses_read && facts.len() == targets.len();

        let statuses = dated
            .iter()
            .filter_map(|(id, page)| {
                facts.get(&page.module).map(|fact| SubmissionUpdate {
                    id: *id,
                    submission: fact.submission,
                })
            })
            .collect();
        let undated = candidates
            .into_iter()
            .filter_map(|(item, course)| {
                let fact = facts.get(&item.module)?;
                // The page is the final word: it may show a due date the
                // course page did not, and the student may be done.
                if fact.dated
                    || matches!(
                        fact.submission,
                        Submission::Submitted | Submission::NothingToSubmit
                    )
                {
                    return None;
                }
                // Due at the end of the week Moodle says it opened. With no
                // opening date there is no date at all, and none is made up.
                let opened = fact.opened;
                Some(Deadline {
                    // Above any calendar event id, and still exact as a
                    // JavaScript number (below 2^53).
                    id: UNDATED_ID_BASE + item.module,
                    title: item.name,
                    course,
                    due_at: opened.map_or(0, end_of_week),
                    url: format!(
                        "{}mod/assign/view.php?id={}",
                        self.origin.as_str(),
                        item.module
                    ),
                    kind: Kind::Assign,
                    submission: fact.submission,
                    undated: true,
                    dateless: opened.is_none(),
                })
            })
            .collect();
        Ok(ClassroomSubmissions {
            statuses,
            undated,
            complete,
        })
    }

    /// Dated work from the month calendars that the action timeline hides
    /// (usually because it is submitted), with its submission status. The
    /// first calendar view on a fresh Moodle session is slow, so this runs
    /// last.
    /// Submission status is read for recent work only, unless `older` asks
    /// for the rest of the semester too (each one is a page read).
    pub(in crate::auth) async fn classroom_finished(
        &self,
        known: &[u64],
        older: bool,
        context: &Context,
    ) -> AuthResult<ClassroomFinished> {
        let now = timestamp()?;
        let (from, through) = self.semester(context).await?;
        let (recent_from, _) = window(now);

        // Month calendars also list work already submitted, which the action
        // timeline hides. Shared with submissions and the `older` pass.
        let months = self.semester_months((from, through), context).await?;
        let months_read = months.iter().all(Option::is_some);
        let mut finished = Vec::new();
        let mut seen_events: HashSet<u64> = known.iter().copied().collect();
        for event in months.into_iter().flatten().flatten() {
            if (from..=through).contains(&event.timestart)
                && seen_events.insert(event.id)
                && let Some(deadline) = event.deadline(&self.origin)
            {
                finished.push(deadline);
            }
        }

        // Recent work first, so the status limit never drops it.
        let mut ordered: Vec<&Deadline> = finished.iter().collect();
        ordered.sort_by_key(|item| std::cmp::Reverse(item.due_at));
        let (recent, earlier): (Vec<&Deadline>, Vec<&Deadline>) = ordered
            .into_iter()
            .partition(|item| item.due_at >= recent_from);
        let wanted = recent
            .iter()
            .chain(if older { earlier.iter() } else { [].iter() });
        let (modules, _) = self.status_targets(
            wanted.filter_map(|item| self.assignment_module(&item.url)),
            STATUS_LIMIT,
        );
        let mut facts = self.assignment_facts(&modules, context).await?;
        let mut older_pending = false;
        if !older {
            // Older work keeps any status already read this session.
            let memo = self.memo.lock().unwrap();
            for page in earlier
                .iter()
                .filter_map(|item| self.assignment_module(&item.url))
            {
                match memo.status(page.module) {
                    Some(fact) => {
                        facts.insert(page.module, fact);
                    }
                    None => older_pending = true,
                }
            }
        }
        for item in &mut finished {
            if let Some(fact) = self
                .assignment_module(&item.url)
                .and_then(|page| facts.get(&page.module))
            {
                item.submission = fact.submission;
            }
        }
        finished.sort_by_key(|item| (item.due_at, item.id));
        let read = modules
            .iter()
            .filter(|page| facts.contains_key(&page.module))
            .count();
        Ok(ClassroomFinished {
            finished,
            complete: months_read && read == modules.len(),
            older_pending,
        })
    }

    /// The current semester, from Moodle's dates for the in-progress courses.
    async fn semester(&self, context: &Context) -> AuthResult<(u64, u64)> {
        let now = timestamp()?;
        let courses = self.classroom_course_list(context).await?;
        Ok(semester_window(&courses, now))
    }

    /// The status page of a canonical assignment or quiz link on this Classroom.
    fn assignment_module(&self, url: &str) -> Option<StatusPage> {
        let url = Url::parse(url).ok()?;
        if url.origin() != self.origin.origin() {
            return None;
        }
        let quiz = match url.path() {
            "/mod/assign/view.php" => false,
            "/mod/quiz/view.php" => true,
            _ => return None,
        };
        let module = module_id(&url).filter(|id| *id > 0)?;
        Some(StatusPage { module, quiz })
    }

    /// `status_targets` with this connection's memory.
    fn status_targets(
        &self,
        pages: impl IntoIterator<Item = StatusPage>,
        limit: usize,
    ) -> (Vec<StatusPage>, usize) {
        let memo = self.memo.lock().unwrap();
        status_targets(pages, |module| memo.status(module).is_some(), limit)
    }

    /// Status, due-date presence and opening date for each assignment page
    /// that could be read.
    async fn assignment_facts(
        &self,
        pages: &[StatusPage],
        context: &Context,
    ) -> AuthResult<HashMap<u64, PageFacts>> {
        let mut read = stream::iter(pages.iter().copied())
            .map(|page| async move { (page.module, self.page_facts(page, context).await) })
            .buffer_unordered(PAGE_CONCURRENCY);
        let mut facts = HashMap::new();
        while let Some((module, fact)) = read.next().await {
            match fact {
                Ok(fact) => {
                    facts.insert(module, fact);
                }
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) => {}
            }
        }
        Ok(facts)
    }

    /// One page's facts, from memory when still fresh. The stages of a
    /// refresh run together and may want the same page, so memory is checked
    /// again once it is this page's turn.
    async fn page_facts(&self, page: StatusPage, context: &Context) -> AuthResult<PageFacts> {
        let remembered = || self.memo.lock().unwrap().status(page.module);
        if let Some(fact) = remembered() {
            return Ok(fact);
        }
        let _slot = self.page_slot(context).await?;
        if let Some(fact) = remembered() {
            return Ok(fact);
        }
        let body = self.read_page(&page.path(), context).await?;
        let fact = if page.quiz {
            PageFacts::parse_quiz(&body)
        } else {
            PageFacts::parse(&body)
        };
        self.memo
            .lock()
            .unwrap()
            .statuses
            .insert(page.module, (Instant::now(), fact));
        Ok(fact)
    }

    /// Each course's format state (its sections and activities), from
    /// memory when fresh, else from one batched call. Submissions,
    /// announcements and materials share it, so a refresh asks once.
    async fn course_states(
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

    /// The month calendars of the semester window, from memory when fresh.
    /// A month Moodle did not answer is `None`.
    async fn semester_months(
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

    /// Course names and parsed pages, from memory when fresh.
    async fn course_pages(
        &self,
        courses: &[(u64, String)],
        context: &Context,
    ) -> AuthResult<Vec<(u64, String, Arc<CoursePage>)>> {
        let mut results = stream::iter(courses.iter().cloned())
            .map(|(id, name)| async move {
                let page = self.course_page(id, context).await;
                (id, name, page)
            })
            .buffer_unordered(PAGE_CONCURRENCY);
        let mut pages = Vec::new();
        while let Some((id, name, page)) = results.next().await {
            match page {
                Ok(page) => pages.push((id, name, page)),
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                // One course failing should not hide the others.
                Err(_) => {}
            }
        }
        Ok(pages)
    }

    async fn course_page(&self, id: u64, context: &Context) -> AuthResult<Arc<CoursePage>> {
        if let Some((at, page)) = self.memo.lock().unwrap().pages.get(&id)
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(Arc::clone(page));
        }
        let lock = {
            let mut inflight = self.inflight_pages.lock().unwrap();
            Arc::clone(inflight.entry(id).or_default())
        };
        let _guard = context.race(lock.lock()).await?;
        if let Some((at, page)) = self.memo.lock().unwrap().pages.get(&id)
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(Arc::clone(page));
        }
        let body = self
            .classroom_page(&format!("/course/view.php?id={id}"), context)
            .await?;
        let page = Arc::new(CoursePage::parse(&body));
        self.memo
            .lock()
            .unwrap()
            .pages
            .insert(id, (Instant::now(), Arc::clone(&page)));
        Ok(page)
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
    async fn checked_courses(&self, context: &Context) -> AuthResult<Vec<(u64, String)>> {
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
    async fn course_changes(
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

    /// The materials of every in-progress course, from one batched call for
    /// their format state. Course pages are read only for courses with
    /// files, to learn each file's type; they are usually in memory already.
    pub(in crate::auth) async fn classroom_materials(
        &self,
        context: &Context,
    ) -> AuthResult<ClassroomMaterials> {
        if let Some((at, materials)) = &self.memo.lock().unwrap().materials
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(materials.clone());
        }
        let courses = self.classroom_course_list(context).await?;
        if courses.is_empty() {
            return Ok(ClassroomMaterials {
                courses: Vec::new(),
                complete: true,
            });
        }
        let key = self.classroom_key.as_deref().ok_or(SESSION_EXPIRED)?;
        // The format state (shared with the other stages) and when each
        // activity last changed, asked at the same time.
        let ids: Vec<u64> = courses.iter().map(|course| course.id).collect();
        let update_args = courses
            .iter()
            .map(|course| {
                json!({
                    "courseid": course.id,
                    "since": course.start.unwrap_or(0),
                    "filter": ["configuration"],
                })
            })
            .collect();
        let (states, updates) = tokio::join!(
            self.course_states(&ids, context),
            self.classroom_ajax_calls(key, UPDATES, update_args, context),
        );
        let states = states?;
        let update_replies: Vec<Value> = match updates {
            Ok(Value::Array(replies)) => replies,
            Err(error) if error == SESSION_EXPIRED => return Err(error),
            // Without it the list still shows, undated, and is not kept.
            _ => Vec::new(),
        };

        let complete = states.len() == courses.len();
        let mut found = Vec::new();
        let mut found_indices = Vec::new();
        for (course_idx, course) in courses.iter().enumerate() {
            let Some(state) = states.get(&course.id) else {
                continue;
            };
            found_indices.push(course_idx);
            found.push(CourseMaterials {
                start: course.start.unwrap_or(0),
                dated: false,
                id: course.id,
                name: course.name.clone(),
                url: course.url.clone(),
                sections: course_materials(state, &self.origin),
            });
        }

        // Apply last-changed timestamps.
        let mut dated = true;
        for (course_idx, course) in found_indices.into_iter().zip(found.iter_mut()) {
            if course.sections.is_empty() {
                continue;
            }
            let Some(reply) = update_replies.get(course_idx).cloned() else {
                dated = false;
                continue;
            };
            let times = match ajax_result(reply) {
                Ok(data) => module_times(&data),
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) => {
                    dated = false;
                    continue;
                }
            };
            course.dated = true;
            for material in course
                .sections
                .iter_mut()
                .flat_map(|section| &mut section.materials)
            {
                material.updated_at = times.get(&material.id).copied();
            }
        }

        let with_files: Vec<(u64, String)> = found
            .iter()
            .filter(|course| {
                course
                    .sections
                    .iter()
                    .flat_map(|section| &section.materials)
                    .any(|material| material.kind == MaterialKind::File)
            })
            .map(|course| (course.id, course.name.clone()))
            .collect();
        let pages: HashMap<u64, Arc<CoursePage>> = self
            .course_pages(&with_files, context)
            .await?
            .into_iter()
            .map(|(id, _, page)| (id, page))
            .collect();
        for course in &mut found {
            let Some(page) = pages.get(&course.id) else {
                continue;
            };
            for material in course
                .sections
                .iter_mut()
                .flat_map(|section| &mut section.materials)
            {
                if material.kind == MaterialKind::File {
                    material.file_type = page.files.get(&material.id).cloned();
                }
            }
        }

        let materials = ClassroomMaterials {
            courses: found,
            complete,
        };
        if complete && dated {
            self.memo.lock().unwrap().materials = Some((Instant::now(), materials.clone()));
        }
        Ok(materials)
    }

    pub(in crate::auth) async fn classroom_announcements(
        &self,
        context: &Context,
    ) -> AuthResult<ClassroomAnnouncements> {
        let courses = self.checked_courses(context).await?;
        let ids: Vec<u64> = courses.iter().map(|(id, _)| *id).collect();
        let states = self.course_states(&ids, context).await?;
        let checked = states.len();
        let mut complete = checked == courses.len();
        let mut seen = HashSet::new();
        let forums: Vec<(u64, String, String)> = courses
            .into_iter()
            .filter_map(|(id, name)| {
                let forum = outline_forum(states.get(&id)?, &self.origin)?;
                seen.insert(forum.clone()).then_some((id, name, forum))
            })
            .collect();

        // Forums read before are only read again when Moodle says they
        // changed since, cannot say, or the copy is too old.
        let cached: HashMap<String, ForumCopy> = {
            let memo = self.memo.lock().unwrap();
            forums
                .iter()
                .filter_map(|(_, _, forum)| Some((forum.clone(), memo.forums.get(forum)?.clone())))
                .collect()
        };
        let asks: Vec<(u64, u64)> = forums
            .iter()
            .filter_map(|(id, _, forum)| {
                let copy = cached.get(forum)?;
                Some((*id, copy.checked.saturating_sub(UPDATES_MARGIN)))
            })
            .collect();
        // Forums with no copy, or one too old to trust, are first asked
        // whether they hold any discussion at all: most are empty.
        let now = Instant::now();
        let unknown: Vec<(u64, u64)> = forums
            .iter()
            .filter(|(_, _, forum)| {
                cached
                    .get(forum)
                    .is_none_or(|copy| !fresh(copy.read, now, FORUM_MAX_AGE))
            })
            .map(|(id, _, _)| (*id, 0))
            .collect();
        let checked_at = timestamp()?;
        let (changes, posted) = tokio::join!(
            self.course_changes(&asks, None, context),
            self.course_changes(&unknown, Some("discussions"), context),
        );
        let (changes, posted) = (changes?, posted?);
        let mut reuse = Vec::new();
        let mut read = Vec::new();
        for (id, name, forum) in forums {
            let copy = cached.get(&forum);
            let module = forum_module(&forum);
            if forum_unchanged(copy, now, changes.get(&id), module) {
                reuse.push((forum, copy.unwrap().posts.clone()));
            } else if never_posted(posted.get(&id), module) {
                reuse.push((forum, Vec::new()));
            } else {
                read.push((name, forum));
            }
        }
        {
            let mut memo = self.memo.lock().unwrap();
            for (forum, posts) in &reuse {
                let copy = memo
                    .forums
                    .entry(forum.clone())
                    .or_insert_with(|| ForumCopy {
                        read: now,
                        checked: checked_at,
                        posts: posts.clone(),
                    });
                copy.checked = checked_at;
                if posts.is_empty() {
                    copy.read = now;
                    copy.posts.clear();
                }
            }
        }

        let results = stream::iter(read)
            .map(|(name, forum)| async move {
                let checked = timestamp()?;
                let page = self.classroom_page(&forum, context).await?;
                let found = forum_posts(&page, &self.origin, &name);
                self.memo.lock().unwrap().forums.insert(
                    forum,
                    ForumCopy {
                        read: Instant::now(),
                        checked,
                        posts: found.clone(),
                    },
                );
                Ok::<_, String>(found)
            })
            .buffer_unordered(PAGE_CONCURRENCY)
            .collect::<Vec<_>>()
            .await;
        let mut posts: Vec<Announcement> = reuse.into_iter().flat_map(|(_, found)| found).collect();
        for result in results {
            match result {
                Ok(found) => posts.extend(found),
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) => complete = false,
            }
        }
        posts.sort_by(|a, b| b.posted_at.cmp(&a.posted_at).then(b.id.cmp(&a.id)));
        Ok(ClassroomAnnouncements {
            posts,
            courses_checked: checked,
            complete,
        })
    }
}

/// Where Classroom sends the student instead of showing `page`, or `None` when
/// it answered. Being sent to sign in means the session expired. Being sent
/// elsewhere on Classroom, or refused, is about that page alone: a lecturer
/// hid, restricted or removed it. So is another website, such as a file kept
/// in OneDrive, which is never followed from here.
pub(super) fn moved_to(response: &Response, page: &Url) -> AuthResult<Option<Url>> {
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
fn enrolled_courses(result: &Value, origin: &Url) -> Vec<ClassroomCourse> {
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

/// What one assignment page says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PageFacts {
    submission: Submission,
    dated: bool,
    opened: Option<u64>,
}

impl PageFacts {
    fn parse(body: &str) -> Self {
        let html = Html::parse_document(body);
        Self {
            submission: submission_status(&html),
            dated: has_due_date(&html),
            opened: opened_at(&html),
        }
    }

    /// A quiz is done once an attempt is finished. Anything else (no attempt,
    /// one in progress, or a page that reads differently) stays unknown.
    fn parse_quiz(body: &str) -> Self {
        let html = Html::parse_document(body);
        Self {
            submission: quiz_status(&html),
            dated: true,
            opened: None,
        }
    }

    pub(super) fn submitted(&self) -> bool {
        self.submission == Submission::Submitted
    }
}

/// "Finished" (Indonesian "Selesai") in a row of the attempts summary.
fn quiz_status(html: &Html) -> Submission {
    let finished = html
        .select(selector("table.quizattemptsummary tbody tr"))
        .any(|row| {
            let text = visible_text(row).to_lowercase();
            (text.contains("finished") || text.contains("selesai"))
                && !text.contains("never submitted")
                && !text.contains("tidak pernah")
        });
    if finished {
        Submission::Submitted
    } else {
        Submission::Unknown
    }
}

/// The pages to learn from, each once: all the remembered ones, which cost
/// nothing, and the first `limit` others. Also how many of those others there
/// are.
fn status_targets(
    pages: impl IntoIterator<Item = StatusPage>,
    remembered: impl Fn(u64) -> bool,
    limit: usize,
) -> (Vec<StatusPage>, usize) {
    let mut seen = HashSet::new();
    let mut reads = 0;
    let targets = pages
        .into_iter()
        .filter(|page| seen.insert(page.module))
        .filter(|page| {
            if remembered(page.module) {
                return true;
            }
            let read = reads < limit;
            reads += usize::from(read);
            read
        })
        .collect();
    (targets, reads)
}

/// A submitted assignment stays submitted, so that answer is kept for the
/// session; anything else is read again after a few minutes.
fn status_fresh(fact: &PageFacts, at: Instant, now: Instant) -> bool {
    fact.submitted() || fresh(at, now, STATUS_TTL)
}

impl Memo {
    /// What an assignment page said, while that still holds.
    fn status(&self, module: u64) -> Option<PageFacts> {
        let (at, fact) = self.statuses.get(&module)?;
        status_fresh(fact, *at, Instant::now()).then_some(*fact)
    }

    /// Forgets that these assignments were submitted, so their pages are
    /// read again. Moodle's timeline lists work only while it needs action,
    /// so one it lists may have been reopened since.
    fn forget_submitted(&mut self, listed: &HashSet<u64>) {
        self.statuses
            .retain(|module, (_, fact)| !(fact.submitted() && listed.contains(module)));
    }
}

/// One assignment as its course's format state lists it.
#[derive(Clone, Debug, PartialEq)]
struct CourseAssignment {
    module: u64,
    name: String,
}

/// What only a rendered course page says: each file's type.
pub(super) struct CoursePage {
    /// File types by module id, from each file's icon.
    files: HashMap<u64, String>,
}

impl CoursePage {
    fn parse(body: &str) -> Self {
        Self {
            files: file_types(&Html::parse_document(body)),
        }
    }
}

/// Classroom draws each file with an icon named for its type, such as
/// `…/f/pdf`, which is the only place a course page says what a file is.
fn file_types(html: &Html) -> HashMap<u64, String> {
    let mut types = HashMap::new();
    for activity in html.select(selector("li.activity.modtype_resource[data-id]")) {
        let Some(id) = activity
            .value()
            .attr("data-id")
            .and_then(|id| id.parse().ok())
        else {
            continue;
        };
        let kind = activity
            .select(selector("img.activityicon"))
            .filter_map(|icon| icon.value().attr("src"))
            .find_map(|src| {
                let kind = src.split("/f/").nth(1)?.split(['?', '/']).next()?;
                (!kind.is_empty()
                    && kind.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
                    }))
                .then(|| kind.to_owned())
            });
        if let Some(kind) = kind {
            types.insert(id, kind);
        }
    }
    types
}

/// One course's sections and materials from its format state, skipping
/// what the student cannot open and sections with nothing to read.
fn course_materials(state: &Value, origin: &Url) -> Vec<MaterialSection> {
    let on_classroom = |url: &str| {
        Url::parse(url)
            .ok()
            .filter(|url| url.origin() == origin.origin())
            .map(|url| url.to_string())
    };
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
        .filter_map(|section| {
            let materials: Vec<Material> = section
                .get("cmlist")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|id| modules.get(&id_text(id)?))
                .filter_map(|module| {
                    if module.get("uservisible").and_then(Value::as_bool) != Some(true) {
                        return None;
                    }
                    let kind = MaterialKind::from_module(module.get("module")?.as_str()?)?;
                    let name = plain_text(module.get("name")?.as_str()?);
                    Some(Material {
                        id: id_text(module.get("id")?)?.parse().ok()?,
                        name: (!name.is_empty()).then_some(name)?,
                        kind,
                        url: on_classroom(module.get("url")?.as_str()?)?,
                        file_type: None,
                        updated_at: None,
                    })
                })
                .collect();
            if materials.is_empty() {
                return None;
            }
            Some(MaterialSection {
                title: section
                    .get("title")
                    .and_then(Value::as_str)
                    .map(plain_text)
                    .unwrap_or_default(),
                url: section
                    .get("sectionurl")
                    .and_then(Value::as_str)
                    .and_then(on_classroom),
                materials,
            })
        })
        .collect()
}

/// Moodle sends ids in its format state as strings or numbers.
fn id_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// The deadline window: the past 14 days to the next 6 weeks, from midnight
/// in Jakarta time.
fn window(now: u64) -> (u64, u64) {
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

fn timestamp() -> AuthResult<u64> {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|_| "Check your device clock and retry.".into())
}

/// Sunday 23:59:59 of the current week in Jakarta time (weeks start on
/// Monday), as a Unix timestamp.
fn end_of_week(now: u64) -> u64 {
    let local_day = (now + WIB_OFFSET) / DAY;
    // 1970-01-01 was a Thursday; Monday = 0 … Sunday = 6.
    let weekday = (local_day + 3) % 7;
    (local_day + (6 - weekday) + 1) * DAY - WIB_OFFSET - 1
}

/// The `id` of a canonical Classroom activity link.
fn module_id(url: &Url) -> Option<u64> {
    url.query_pairs()
        .find(|(key, _)| key == "id")?
        .1
        .parse()
        .ok()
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
async fn batch_answers<T, Fut>(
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

/// The data of a single AJAX reply, with Moodle's errors mapped.
fn ajax_result(reply: Value) -> AuthResult<Value> {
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

fn calendar_page(reply: Value) -> AuthResult<CalendarPage> {
    serde_json::from_value(ajax_result(reply)?)
        .map_err(|_| "Classroom returned an invalid deadline timeline.".into())
}

/// A course's format state, which Moodle sends as JSON inside a string.
fn format_state(reply: Value) -> AuthResult<Arc<Value>> {
    ajax_result(reply)?
        .as_str()
        .and_then(|text| serde_json::from_str(text).ok())
        .map(Arc::new)
        .ok_or("Classroom returned an invalid response.".into())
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
    fn deadline(self, origin: &Url) -> Option<Deadline> {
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

fn plain_text(text: &str) -> String {
    Html::parse_fragment(text)
        .root_element()
        .text()
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The title as Classroom displays it, including the section when supplied.
fn course_name(text: &str) -> String {
    plain_text(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text a sighted reader sees: skips Moodle's screen-reader-only spans and
/// collapses whitespace.
fn visible_text(element: ElementRef) -> String {
    fn walk(element: ElementRef, out: &mut String) {
        for child in element.children() {
            match child.value() {
                Node::Text(text) => out.push_str(text),
                Node::Element(el) => {
                    let hidden = el
                        .attr("class")
                        .is_some_and(|c| c.contains("accesshide") || c.contains("sr-only"));
                    if !hidden && let Some(child) = ElementRef::wrap(child) {
                        walk(child, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = String::new();
    walk(element, &mut out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether an assignment page shows a due date: Moodle's activity dates
/// ("Due:" / "Tenggat:") or a "Time remaining" row in the status table.
fn has_due_date(html: &Html) -> bool {
    let dates = html
        .select(selector("[data-region='activity-dates'], .activity-dates"))
        .map(|el| visible_text(el).to_lowercase())
        .any(|text| {
            ["due:", "tenggat", "batas waktu", "jatuh tempo"]
                .iter()
                .any(|word| text.contains(word))
        });
    dates
        || html
            .select(selector(".submissionstatustable th"))
            .map(|th| visible_text(th).to_lowercase())
            .any(|text| text.contains("time remaining") || text.contains("sisa waktu"))
}

/// When an assignment opened, from Moodle's activity dates
/// ("Opened: Wednesday, 18 November 2026, 12:00 AM", or Indonesian
/// "Dibuka:"), as a Unix timestamp in Jakarta time.
fn opened_at(html: &Html) -> Option<u64> {
    html.select(selector(
        "[data-region='activity-dates'] div, .activity-dates div",
    ))
    .map(visible_text)
    .find_map(|line| {
        let lower = line.to_lowercase();
        let rest = ["opened:", "opens:", "dibuka:", "buka:"]
            .iter()
            .find_map(|label| lower.strip_prefix(label))?;
        parse_moodle_date(rest)
    })
}

/// "Wednesday, 18 November 2026, 12:00 AM" (time optional, 12- or 24-hour,
/// English or Indonesian month) to a Unix timestamp in Jakarta time.
fn parse_moodle_date(text: &str) -> Option<u64> {
    const MONTHS: [&[&str]; 12] = [
        &["january", "januari", "jan"],
        &["february", "februari", "feb"],
        &["march", "maret", "mar"],
        &["april", "apr"],
        &["may", "mei"],
        &["june", "juni", "jun"],
        &["july", "juli", "jul"],
        &["august", "agustus", "aug", "agu"],
        &["september", "sep"],
        &["october", "oktober", "oct", "okt"],
        &["november", "nov"],
        &["december", "desember", "dec", "des"],
    ];
    let words: Vec<String> = text
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let month_at = words
        .iter()
        .position(|w| MONTHS.iter().any(|names| names.contains(&w.as_str())))?;
    let month = MONTHS
        .iter()
        .position(|names| names.contains(&words[month_at].as_str()))? as i64
        + 1;
    let day: i64 = words.get(month_at.checked_sub(1)?)?.parse().ok()?;
    let year: i64 = words.get(month_at + 1)?.parse().ok()?;
    if !(1..=31).contains(&day) || !(2000..=2100).contains(&year) {
        return None;
    }
    let (mut hour, mut minute) = (0, 0);
    if let Some(clock) = words.get(month_at + 2) {
        let clock = clock.replace('.', ":");
        if let Some((h, m)) = clock.split_once(':') {
            hour = h.parse().unwrap_or(0);
            minute = m.parse().unwrap_or(0);
            match words.get(month_at + 3).map(String::as_str) {
                Some("pm") if hour < 12 => hour += 12,
                Some("am") if hour == 12 => hour = 0,
                _ => {}
            }
        }
    }
    // Days from civil (Howard Hinnant's algorithm).
    let (y, m) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let local = days * DAY as i64 + hour * 3_600 + minute * 60;
    u64::try_from(local - WIB_OFFSET as i64).ok()
}

/// The submission status row, in English or Indonesian.
fn submission_status(html: &Html) -> Submission {
    for row in html.select(selector(".submissionstatustable tr")) {
        let Some(th) = row.select(selector("th")).next() else {
            continue;
        };
        let heading = visible_text(th).to_lowercase();
        if !(heading.contains("submission status")
            || heading.contains("status pengiriman")
            || heading.contains("status pengumpulan"))
        {
            continue;
        }
        let Some(td) = row.select(selector("td")).next() else {
            return Submission::Unknown;
        };
        let class = td.value().attr("class").unwrap_or("");
        let text = visible_text(td).to_lowercase();
        return if class.contains("submissionstatussubmitted")
            || text.contains("submitted for grading")
            || text.contains("dikirim untuk dinilai")
            || text.contains("telah dikumpulkan")
        {
            Submission::Submitted
        } else if class.contains("submissionstatusdraft") || text.contains("draft") {
            Submission::Draft
        } else if text.contains("nothing to be submitted")
            || text.contains("nothing to submit")
            // Offline work: "This assignment does not require you to submit
            // anything online".
            || text.contains("does not require you to submit")
            || text.contains("tidak memerlukan anda")
        {
            Submission::NothingToSubmit
        } else if text.contains("no submission")
            || text.contains("no attempt")
            || text.contains("belum ada")
            || text.contains("tidak ada")
        {
            Submission::NotSubmitted
        } else {
            Submission::Unknown
        };
    }
    Submission::Unknown
}

/// The activities a student can open in a course's format state, in course
/// order, as (module id, Moodle module name, display name, link path).
fn open_activities(state: &Value, origin: &Url) -> Vec<(u64, String, String, String)> {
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

/// The course's assignments, once each, from its format state.
fn outline_assignments(state: &Value, origin: &Url) -> Vec<CourseAssignment> {
    let mut seen = HashSet::new();
    open_activities(state, origin)
        .into_iter()
        .filter(|(id, kind, name, _)| kind == "assign" && !name.is_empty() && seen.insert(*id))
        .map(|(module, _, name, _)| CourseAssignment { module, name })
        .collect()
}

/// The course's announcements forum: a forum named like one, or the first
/// forum in the course (Moodle puts the news forum first).
fn outline_forum(state: &Value, origin: &Url) -> Option<String> {
    let mut first = None;
    for (_, kind, name, path) in open_activities(state, origin) {
        if kind != "forum" {
            continue;
        }
        let name = name.to_lowercase();
        if ["announcement", "pengumuman", "news", "berita"]
            .iter()
            .any(|word| name.contains(word))
        {
            return Some(path);
        }
        first.get_or_insert(path);
    }
    first
}

/// Discussions listed on a forum page, newest first as Moodle shows them.
fn forum_posts(body: &str, origin: &Url, course: &str) -> Vec<Announcement> {
    let html = Html::parse_document(body);
    let mut seen = HashSet::new();
    let mut posts = Vec::new();
    for link in html.select(selector("a[href*='/mod/forum/discuss.php']")) {
        let Some(url) = link.value().attr("href").and_then(|h| origin.join(h).ok()) else {
            continue;
        };
        if url.origin() != origin.origin() || url.path() != "/mod/forum/discuss.php" {
            continue;
        }
        // Reply and permalink anchors carry `parent` or a fragment.
        if url.query_pairs().any(|(key, _)| key == "parent") || url.fragment().is_some() {
            continue;
        }
        let Some(id) = url
            .query_pairs()
            .find(|(key, _)| key == "d")
            .and_then(|(_, v)| v.parse::<u64>().ok())
            .filter(|id| *id > 0)
        else {
            continue;
        };
        let mut title = visible_text(link);
        if title.is_empty() {
            title = link.value().attr("title").unwrap_or("").trim().to_owned();
        }
        if title.is_empty() || !seen.insert(id) {
            continue;
        }
        let posted_at = link
            .ancestors()
            .filter_map(ElementRef::wrap)
            .find(|el| el.value().name() == "tr" || el.value().attr("data-discussionid").is_some())
            .and_then(|row| row.select(selector("time[datetime]")).next())
            .and_then(|time| time.value().attr("datetime"))
            .map(str::to_owned);
        posts.push(Announcement {
            id,
            title,
            course: course.to_owned(),
            url: format!("{}mod/forum/discuss.php?d={id}", origin.as_str()),
            posted_at,
        });
        if posts.len() == POSTS_PER_COURSE {
            break;
        }
    }
    posts
}

#[cfg(test)]
mod tests {
    use super::super::stand_in;
    use super::*;
    use std::sync::Mutex;

    fn origin() -> Url {
        Url::parse("https://classroom.its.ac.id/").unwrap()
    }

    fn context() -> Context {
        Context::new(tokio_util::sync::CancellationToken::new())
    }

    /// A Classroom that gives each page as a status with headers, and a body.
    /// Also the pages it was asked for.
    fn classroom(
        page: impl Fn(&str) -> (&'static str, String) + Send + Sync + 'static,
    ) -> (Connection, Arc<Mutex<Vec<String>>>) {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&asked);
        let server = stand_in::serve(move |path, _, stream| {
            log.lock().unwrap().push(path.to_owned());
            let (head, body) = page(path);
            stand_in::reply(stream, head, &body);
        });
        (stand_in::classroom(server, Duration::from_secs(20)), asked)
    }

    /// The course each call of an AJAX POST is about.
    fn courses_asked(body: &str) -> Vec<u64> {
        let calls: Vec<Value> = serde_json::from_str(body).unwrap();
        calls
            .iter()
            .map(|call| call["args"]["courseid"].as_u64().unwrap())
            .collect()
    }

    /// Moodle's reply to a call that failed, after which it answers no more.
    fn exception() -> Value {
        json!({ "error": true, "exception": { "errorcode": "invalidrecord" } })
    }

    fn fact(submission: Submission) -> PageFacts {
        PageFacts {
            submission,
            dated: false,
            opened: None,
        }
    }

    /// A format state shaped like Classroom's: ids as strings, sections
    /// listing their modules in order.
    fn course_state() -> Value {
        let module = |id: &str, module: &str, name: &str, visible: bool| {
            json!({
                "id": id, "module": module, "name": name, "uservisible": visible,
                "url": format!("https://classroom.its.ac.id/mod/{module}/view.php?id={id}")
            })
        };
        json!({
            "section": [
                { "id": "1", "title": "Introduction", "visible": true, "cmlist": ["10"],
                  "sectionurl": "https://classroom.its.ac.id/course/section.php?id=1" },
                { "id": "2", "title": "Week 1 &amp; 2", "visible": true,
                  "cmlist": ["22", "20", "21", "23", "24"],
                  "sectionurl": "https://classroom.its.ac.id/course/section.php?id=2" },
                { "id": "3", "title": "Hidden", "visible": false, "cmlist": ["30"] },
                { "id": "4", "title": "Elsewhere", "visible": true, "cmlist": ["40"] }
            ],
            "cm": [
                module("10", "forum", "Announcements", true),
                module("20", "resource", "Slides", true),
                module("21", "url", "Course folder", true),
                module("22", "page", "Read me first", true),
                module("23", "assign", "Assignment 1", true),
                module("24", "resource", "Restricted", false),
                module("30", "resource", "Draft", true),
                { "id": "40", "module": "url", "name": "Off site", "uservisible": true,
                  "url": "https://example.com/mod/url/view.php?id=40" }
            ]
        })
    }

    #[test]
    fn materials_keep_the_course_order_and_only_what_the_student_can_open() {
        let sections = course_materials(&course_state(), &origin());
        assert_eq!(sections.len(), 1);
        let section = &sections[0];
        assert_eq!(section.title, "Week 1 & 2");
        assert_eq!(
            section.url.as_deref(),
            Some("https://classroom.its.ac.id/course/section.php?id=2")
        );
        let listed: Vec<(&str, MaterialKind)> = section
            .materials
            .iter()
            .map(|material| (material.name.as_str(), material.kind))
            .collect();
        assert_eq!(
            listed,
            [
                ("Read me first", MaterialKind::Page),
                ("Slides", MaterialKind::File),
                ("Course folder", MaterialKind::Link),
            ]
        );
        assert_eq!(section.materials[1].id, 20);
    }

    #[test]
    fn file_types_come_from_each_files_icon() {
        let html = Html::parse_document(
            r#"<ul>
            <li class="activity resource modtype_resource" data-id="20">
              <img class="activityicon" src="https://classroom.its.ac.id/theme/image.php/remui/core/1/f/pdf?filtericon=1"></li>
            <li class="activity resource modtype_resource" data-id="21">
              <img class="activityicon" src="https://classroom.its.ac.id/theme/image.php/remui/resource/1/monologo"></li>
            <li class="activity url modtype_url" data-id="22">
              <img class="activityicon" src="https://classroom.its.ac.id/theme/image.php/remui/core/1/f/pdf"></li>
            </ul>"#,
        );
        assert_eq!(file_types(&html), HashMap::from([(20, "pdf".to_owned())]));
    }

    #[test]
    fn material_times_are_when_the_settings_were_saved() {
        // The shape Classroom returned for a course asked for "configuration".
        let data = json!({ "instances": [
            { "contextlevel": "module", "id": 357804,
              "updates": [{ "name": "configuration", "timeupdated": 1788335383 }] },
            { "contextlevel": "module", "id": 390796,
              "updates": [{ "name": "submissions", "itemids": [733238] },
                          { "name": "configuration", "timeupdated": 1790735971 }] },
            { "contextlevel": "module", "id": 5,
              "updates": [{ "name": "contentfiles", "itemids": [1] }] },
            { "contextlevel": "course", "id": 20050,
              "updates": [{ "name": "configuration", "timeupdated": 1 }] }
        ], "warnings": [] });
        assert_eq!(
            module_times(&data),
            HashMap::from([(357804, 1788335383), (390796, 1790735971)])
        );
    }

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

    fn calendar_month(id: u64) -> Value {
        json!({"error": false, "data": {"weeks": [{"days": [{"events": [{
            "id": id, "name": "Quiz", "eventtype": "close", "timestart": 123,
            "url": "/mod/quiz/view.php?id=4"
        }]}]}]}})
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

    #[tokio::test]
    async fn a_hidden_assignment_does_not_end_the_session() {
        let (connection, _) = classroom(|path| match path {
            "/mod/assign/view.php?id=1" => (
                "303 See Other\r\nLocation: /course/view.php?id=9",
                "".into(),
            ),
            "/mod/assign/view.php?id=2" => ("403 Forbidden", "".into()),
            "/mod/assign/view.php?id=3" => ("200 OK", status_page("<td>No attempt</td>")),
            _ => ("303 See Other\r\nLocation: /login/index.php", "".into()),
        });
        let read = async |modules: &[u64]| {
            let pages: Vec<StatusPage> = modules
                .iter()
                .copied()
                .map(StatusPage::assignment)
                .collect();
            connection.assignment_facts(&pages, &context()).await
        };
        let facts = read(&[1, 2, 3]).await.unwrap();
        assert_eq!(facts, HashMap::from([(3, fact(Submission::NotSubmitted))]));
        assert_eq!(read(&[4]).await, Err(SESSION_EXPIRED.into()));
    }

    #[test]
    fn duplicate_and_remembered_assignments_do_not_use_the_status_budget() {
        let pages = |modules: std::ops::RangeInclusive<u64>| -> Vec<StatusPage> {
            modules.map(StatusPage::assignment).collect()
        };
        let limit = STATUS_LIMIT as u64;
        let modules = || {
            std::iter::repeat_n(1, STATUS_LIMIT)
                .chain(2..200)
                .map(StatusPage::assignment)
        };
        assert_eq!(
            status_targets(modules(), |_| false, STATUS_LIMIT),
            (pages(1..=limit), STATUS_LIMIT)
        );
        // The first ten are remembered, so ten more can be read.
        assert_eq!(
            status_targets(modules(), |module| module <= 10, STATUS_LIMIT),
            (pages(1..=limit + 10), STATUS_LIMIT)
        );
        // Remembered pages count even when nothing is left to read with.
        assert_eq!(
            status_targets(modules(), |module| module == 150, 0),
            (pages(150..=150), 0)
        );
    }

    #[tokio::test]
    async fn the_newest_assignments_and_listed_ones_are_read_first() {
        let (connection, asked) = classroom(|_| ("200 OK", status_page("<td>No submission</td>")));
        let now = Instant::now();
        {
            let mut memo = connection.memo.lock().unwrap();
            memo.courses = Some((
                now,
                enrolled_courses(
                    &json!({ "courses": [{ "id": 5, "fullname": "Kriptografi (A)" }] }),
                    &origin(),
                ),
            ));
            // Fifty assignments with no due date, the ten oldest submitted.
            let modules: Vec<u64> = (101..=150).collect();
            let state = json!({
                "section": [{ "visible": true, "cmlist": modules }],
                "cm": modules.iter().map(|id| json!({
                    "id": id, "module": "assign", "name": "Tugas", "uservisible": true,
                    "url": format!("https://classroom.its.ac.id/mod/assign/view.php?id={id}"),
                })).collect::<Vec<Value>>(),
            });
            memo.states.insert(5, (now, Arc::new(state)));
            // The timeline lists 7, so that it was submitted is out of date.
            for module in (101..=110).chain([7]) {
                memo.statuses
                    .insert(module, (now, fact(Submission::Submitted)));
            }
        }
        let known = [KnownAssignment {
            id: 70,
            url: "https://classroom.its.ac.id/mod/assign/view.php?id=7".into(),
        }];
        let found = connection
            .classroom_submissions(&known, &context())
            .await
            .unwrap();
        assert!(found.complete);
        assert_eq!(found.statuses[0].submission, Submission::NotSubmitted);
        let listed: Vec<u64> = found
            .undated
            .iter()
            .map(|item| item.id - UNDATED_ID_BASE)
            .collect();
        assert_eq!(listed, (112..=150).collect::<Vec<_>>());
        let mut read: Vec<u64> = asked
            .lock()
            .unwrap()
            .iter()
            .filter_map(|path| module_id(&origin().join(path).unwrap()))
            .collect();
        read.sort_unstable();
        assert_eq!(read, [7].into_iter().chain(112..=150).collect::<Vec<_>>());
    }

    #[tokio::test]
    async fn a_page_read_while_waiting_is_not_read_again() {
        let (connection, asked) = classroom(|_| ("200 OK", status_page("<td>No submission</td>")));
        let submitted = fact(Submission::Submitted);
        let slots = connection
            .page_slots
            .acquire_many(PAGE_CONCURRENCY as u32)
            .await
            .unwrap();
        let context = context();
        let waiting = connection.page_facts(StatusPage::assignment(7), &context);
        let another = async {
            let mut memo = connection.memo.lock().unwrap();
            memo.statuses.insert(7, (Instant::now(), submitted));
            drop(slots);
        };
        let (found, ()) = tokio::join!(biased; waiting, another);
        assert_eq!(found, Ok(submitted));
        assert!(asked.lock().unwrap().is_empty());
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

    fn status_page(cell: &str) -> String {
        format!(
            r#"<div class="submissionstatustable"><table class="generaltable"><tbody>
            <tr><th class="cell c0">Submission status</th>{cell}</tr>
            <tr><th>Grading status</th><td>Not graded</td></tr></tbody></table></div>"#
        )
    }

    #[test]
    fn a_quiz_is_done_once_an_attempt_is_finished() {
        let page = |rows: &str| {
            PageFacts::parse_quiz(&format!(
                r#"<table class="generaltable quizattemptsummary"><thead><tr><th>Attempt</th><th>State</th></tr></thead><tbody>{rows}</tbody></table>"#
            ))
            .submission
        };
        assert_eq!(
            page(
                r#"<tr><td>1</td><td>Finished<span class="statedetails">Submitted Thursday, 3 December 2026, 10:12 AM</span></td></tr>"#
            ),
            Submission::Submitted
        );
        assert_eq!(
            page("<tr><td>1</td><td>Selesai<span>Dikirim Kamis</span></td></tr>"),
            Submission::Submitted
        );
        assert_eq!(
            page("<tr><td>1</td><td>In progress</td></tr>"),
            Submission::Unknown
        );
        assert_eq!(
            page("<tr><td>1</td><td>Never submitted</td></tr>"),
            Submission::Unknown
        );
        assert_eq!(
            PageFacts::parse_quiz("<button>Attempt quiz</button>").submission,
            Submission::Unknown
        );
    }

    #[test]
    fn submission_status_reads_the_status_row() {
        let read = |cell: &str| PageFacts::parse(&status_page(cell)).submission;
        assert_eq!(
            read(r#"<td class="cell c1 lastcol">No submissions have been made yet</td>"#),
            Submission::NotSubmitted
        );
        assert_eq!(
            read(r#"<td class="submissionstatussubmitted cell c1">Submitted for grading</td>"#),
            Submission::Submitted
        );
        assert_eq!(read("<td>Draft (not submitted)</td>"), Submission::Draft);
        assert_eq!(read("<td>No attempt</td>"), Submission::NotSubmitted);
        // Offline work is done in class, not submitted in Classroom.
        assert_eq!(
            read("<td>This assignment does not require you to submit anything online</td>"),
            Submission::NothingToSubmit
        );
        assert_eq!(read("<td>Something new</td>"), Submission::Unknown);
        assert_eq!(
            PageFacts::parse("<p>No table</p>").submission,
            Submission::Unknown
        );
    }

    #[test]
    fn end_of_week_is_sunday_night_in_jakarta() {
        // Wednesday 2026-12-02 10:00 WIB -> Sunday 2026-12-06 23:59:59 WIB.
        let wednesday = 1_796_180_400;
        let sunday_end = 1_796_576_399;
        assert_eq!(end_of_week(wednesday), sunday_end);
        // Sunday 23:00 WIB is still this week.
        assert_eq!(end_of_week(sunday_end - 3_599), sunday_end);
        // Monday 00:00 WIB starts the next week.
        assert_eq!(end_of_week(sunday_end + 1), sunday_end + 7 * DAY);
    }

    #[test]
    fn due_dates_are_detected_on_assignment_pages() {
        assert!(PageFacts::parse(
            r#"<div data-region="activity-dates"><div><strong>Opened:</strong> Monday</div><div><strong>Due:</strong> Friday</div></div>"#
        ).dated);
        assert!(PageFacts::parse(
            r#"<div class="submissionstatustable"><table><tr><th>Time remaining</th><td>2 days</td></tr></table></div>"#
        ).dated);
        assert!(!PageFacts::parse(
            r#"<div data-region="activity-dates"><div><strong>Opened:</strong> Monday</div></div>
               <div class="submissionstatustable"><table><tr><th>Submission status</th><td>No attempt</td></tr></table></div>"#
        ).dated);
    }

    #[test]
    fn opening_dates_are_read_in_jakarta_time() {
        let page = r#"<div class="activity-dates"><div><strong>Opened:</strong> Wednesday, 18 November 2026, 12:00 AM</div></div>"#;
        // 2026-11-18 00:00 WIB = 2026-11-17 17:00 UTC.
        assert_eq!(PageFacts::parse(page).opened, Some(1_794_934_800));
        // The week it opened ends Sunday 2026-11-22 23:59:59 WIB.
        assert_eq!(end_of_week(1_794_934_800), 1_794_934_800 + 5 * DAY - 1);
        assert_eq!(
            parse_moodle_date("Rabu, 30 September 2026, 13.30"),
            Some(1_790_749_800)
        );
        assert_eq!(
            parse_moodle_date("Monday, 1 June 2026, 12:15 PM").map(|t| (t + WIB_OFFSET) % DAY),
            Some(12 * 3_600 + 900)
        );
        assert_eq!(
            PageFacts::parse(
                r#"<div class="activity-dates"><div>Due: Friday, 1 May 2026</div></div>"#
            )
            .opened,
            None
        );
        assert_eq!(parse_moodle_date("sometime soon"), None);
    }

    #[test]
    fn submitted_statuses_are_kept_and_others_expire() {
        let start = Instant::now();
        let later = start + Duration::from_secs(6 * 60);
        assert!(status_fresh(&fact(Submission::Submitted), start, later));
        assert!(!status_fresh(&fact(Submission::NotSubmitted), start, later));
        assert!(status_fresh(
            &fact(Submission::NotSubmitted),
            start,
            start + Duration::from_secs(60)
        ));
        assert!(super::fresh(
            start,
            start + Duration::from_secs(5),
            PAGE_TTL
        ));
        assert!(!super::fresh(start, start + PAGE_TTL, PAGE_TTL));
    }

    #[test]
    fn a_refresh_keeps_only_submitted_work_the_timeline_does_not_list() {
        let mut memo = Memo::default();
        let now = Instant::now();
        for (module, submission) in [
            (1, Submission::Submitted),
            (2, Submission::Submitted),
            (3, Submission::NotSubmitted),
            (4, Submission::NothingToSubmit),
        ] {
            memo.statuses.insert(module, (now, fact(submission)));
        }
        // Without a refresh, only "submitted" is dropped for listed work.
        memo.forget_submitted(&HashSet::from([2, 3]));
        assert_eq!(memo.status(2), None);
        assert_eq!(memo.status(3), Some(fact(Submission::NotSubmitted)));
        memo.clear_classroom_refresh();
        assert_eq!(memo.status(1), Some(fact(Submission::Submitted)));
        assert_eq!((memo.status(3), memo.status(4)), (None, None));
    }

    #[test]
    fn outlines_give_the_assignments_and_the_announcements_forum() {
        let state = course_state();
        assert_eq!(
            outline_assignments(&state, &origin()),
            vec![CourseAssignment {
                module: 23,
                name: "Assignment 1".into()
            }]
        );
        assert_eq!(
            outline_forum(&state, &origin()).as_deref(),
            Some("/mod/forum/view.php?id=10")
        );
    }

    #[test]
    fn outline_forum_prefers_announcements_and_stays_on_classroom() {
        let module = |id: &str, name: &str, url: String| json!({ "id": id, "module": "forum", "name": name, "uservisible": true, "url": url });
        let classroom =
            |id: &str| format!("https://classroom.its.ac.id/mod/forum/view.php?id={id}");
        let state = json!({
            "section": [{ "id": "1", "visible": true, "cmlist": ["1", "20", "21"] }],
            "cm": [
                module("1", "Announcements", "https://evil.example/mod/forum/view.php?id=1".into()),
                module("20", "Diskusi", classroom("20")),
                module("21", "Pengumuman", classroom("21")),
            ]
        });
        assert_eq!(
            outline_forum(&state, &origin()).as_deref(),
            Some("/mod/forum/view.php?id=21")
        );
        let plain = json!({
            "section": [{ "id": "1", "visible": true, "cmlist": ["30"] }],
            "cm": [module("30", "General", classroom("30"))]
        });
        assert_eq!(
            outline_forum(&plain, &origin()).as_deref(),
            Some("/mod/forum/view.php?id=30")
        );
        assert_eq!(outline_forum(&json!({}), &origin()), None);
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
    fn only_forums_moodle_lists_no_discussion_for_are_empty() {
        let listed = HashSet::from([72]);
        assert!(never_posted(Some(&listed), Some(71)));
        assert!(!never_posted(Some(&listed), Some(72)));
        // No answer for the course, or no module id: read the page.
        assert!(!never_posted(None, Some(71)));
        assert!(!never_posted(Some(&listed), None));
    }

    #[test]
    fn forums_are_reused_only_when_moodle_says_nothing_changed() {
        let now = Instant::now();
        let copy = ForumCopy {
            read: now,
            checked: 0,
            posts: Vec::new(),
        };
        let quiet = HashSet::from([5]);
        let changed = HashSet::from([72]);
        assert!(forum_unchanged(Some(&copy), now, Some(&quiet), Some(72)));
        // Moodle lists the forum: read it again.
        assert!(!forum_unchanged(Some(&copy), now, Some(&changed), Some(72)));
        // No copy, no answer for the course, or no module id: read it.
        assert!(!forum_unchanged(None, now, Some(&quiet), Some(72)));
        assert!(!forum_unchanged(Some(&copy), now, None, Some(72)));
        assert!(!forum_unchanged(Some(&copy), now, Some(&quiet), None));
        // A copy older than the limit is read again regardless.
        assert!(!forum_unchanged(
            Some(&copy),
            now + FORUM_MAX_AGE,
            Some(&quiet),
            Some(72)
        ));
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
    fn course_names_keep_the_class_section() {
        assert_eq!(course_name("Kriptografi (A)"), "Kriptografi (A)");
        assert_eq!(
            course_name("Keamanan Web dan Aplikasi (M00)"),
            "Keamanan Web dan Aplikasi (M00)"
        );
        assert_eq!(
            course_name("Aplikasi Teknologi &amp; Transformasi Digital  (MPB)"),
            "Aplikasi Teknologi & Transformasi Digital (MPB)"
        );
        assert_eq!(
            course_name("Interaksi Manusia (Lanjut)"),
            "Interaksi Manusia (Lanjut)"
        );
        assert_eq!(course_name("Kalkulus 1"), "Kalkulus 1");
    }

    #[test]
    fn module_ids_come_from_the_link() {
        assert_eq!(
            module_id(&origin().join("/mod/assign/view.php?id=45").unwrap()),
            Some(45)
        );
    }

    #[test]
    fn forum_posts_list_discussions_once() {
        let body = r#"<table class="discussion-list"><tbody>
            <tr class="discussion" data-discussionid="5">
              <th class="topic"><a href="https://classroom.its.ac.id/mod/forum/discuss.php?d=5" title="Quiz moved">Quiz moved</a></th>
              <td><time datetime="2026-11-30T09:00:00+07:00">30 Nov</time>
                  <a href="https://classroom.its.ac.id/mod/forum/discuss.php?d=5&parent=77">Last post</a></td></tr>
            <tr class="discussion" data-discussionid="4">
              <th><a href="/mod/forum/discuss.php?d=4">Welcome</a></th></tr>
            <tr><th><a href="https://evil.example/mod/forum/discuss.php?d=9">Phish</a></th></tr>
            </tbody></table>
            <div class="forumnodiscuss alert">(No announcements have been posted yet.)</div>"#;
        let posts = forum_posts(body, &origin(), "Data Mining");
        assert_eq!(posts.len(), 2);
        assert_eq!(posts[0].title, "Quiz moved");
        assert_eq!(
            posts[0].posted_at.as_deref(),
            Some("2026-11-30T09:00:00+07:00")
        );
        assert_eq!(
            posts[0].url,
            "https://classroom.its.ac.id/mod/forum/discuss.php?d=5"
        );
        assert_eq!(posts[1].id, 4);
        assert_eq!(posts[1].posted_at, None);
        assert!(
            forum_posts(
                r#"<div class="forumnodiscuss">None yet.</div>"#,
                &origin(),
                "X"
            )
            .is_empty()
        );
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
