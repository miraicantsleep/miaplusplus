//! Whether the student has handed in, from the assignment and quiz pages, and
//! assignments without a due date.
use super::super::{AuthResult, Connection, Context, Memo, fresh, selector};
use super::{
    DAY, SESSION_EXPIRED, WIB_OFFSET,
    courses::{open_activities, window},
    deadlines::{Deadline, Kind},
    requests::PAGE_CONCURRENCY,
    text::{module_id, parse_moodle_date, visible_text},
    timestamp,
};
use futures_util::{StreamExt, stream};
use scraper::Html;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};
use tauri::Url;

/// Ids for undated assignments start here, clear of calendar event ids.
const UNDATED_ID_BASE: u64 = 1_000_000_000_000;
/// How long an unsubmitted assignment's status is reused.
const STATUS_TTL: Duration = Duration::from_secs(5 * 60);
/// Most assignment pages read for submission status in one refresh, not
/// counting the ones whose answer is still in memory.
const STATUS_LIMIT: usize = 40;

/// What Classroom says about the student's own submission. Only
/// assignments have one; other kinds are `NotApplicable`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Submission {
    Submitted,
    Draft,
    NotSubmitted,
    NothingToSubmit,
    Unknown,
    NotApplicable,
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

impl Connection {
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
}

/// What one assignment page says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::auth::apps) struct PageFacts {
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

    pub(in crate::auth::apps) fn submitted(&self) -> bool {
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

/// Sunday 23:59:59 of the current week in Jakarta time (weeks start on
/// Monday), as a Unix timestamp.
fn end_of_week(now: u64) -> u64 {
    let local_day = (now + WIB_OFFSET) / DAY;
    // 1970-01-01 was a Thursday; Monday = 0 … Sunday = 6.
    let weekday = (local_day + 3) % 7;
    (local_day + (6 - weekday) + 1) * DAY - WIB_OFFSET - 1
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

/// The course's assignments, once each, from its format state.
fn outline_assignments(state: &Value, origin: &Url) -> Vec<CourseAssignment> {
    let mut seen = HashSet::new();
    open_activities(state, origin)
        .into_iter()
        .filter(|(id, kind, name, _)| kind == "assign" && !name.is_empty() && seen.insert(*id))
        .map(|(module, _, name, _)| CourseAssignment { module, name })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{
        PAGE_TTL,
        announcements::outline_forum,
        courses::enrolled_courses,
        testing::{classroom, context, course_state, origin},
    };
    use super::*;
    use serde_json::json;
    use std::sync::Arc;

    fn fact(submission: Submission) -> PageFacts {
        PageFacts {
            submission,
            dated: false,
            opened: None,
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
}
