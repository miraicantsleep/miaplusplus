//! Classroom, which is Moodle: what each page of the app shows from it, one file
//! for each subject. They share how Classroom is asked and the courses.
use super::AuthResult;
use std::time::{Duration, SystemTime};

mod announcements;
mod courses;
mod deadlines;
mod materials;
mod requests;
mod submissions;
#[cfg(test)]
mod testing;
mod text;

pub use announcements::ClassroomAnnouncements;
pub(super) use announcements::ForumCopy;
pub use courses::ClassroomCourse;
pub(super) use courses::{COURSES, courses_args, parse_courses_reply};
pub(super) use deadlines::CalendarEvent;
pub use deadlines::ClassroomTimeline;
pub use materials::ClassroomMaterials;
pub(super) use materials::CoursePage;
pub(super) use requests::{PAGE_CONCURRENCY, moved_to};
pub(super) use submissions::PageFacts;
pub use submissions::{ClassroomFinished, ClassroomSubmissions, KnownAssignment};

pub(in crate::auth) const SESSION_EXPIRED: &str =
    "The Classroom session expired. Reconnect Classroom and try again.";
pub(super) const UNAVAILABLE: &str = "This material is no longer available in Classroom. Your lecturer may have hidden or removed it.";
pub(super) const WEB_PAGE: &str =
    "This material opens as a web page. Use Open in Classroom instead.";
const DAY: u64 = 86_400;
const WIB_OFFSET: u64 = 7 * 3_600;
/// How long course pages and the course list are reused.
const PAGE_TTL: Duration = Duration::from_secs(10 * 60);

fn timestamp() -> AuthResult<u64> {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|_| "Check your device clock and retry.".into())
}
