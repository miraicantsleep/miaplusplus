//! What lecturers announced in each course's forum.
use super::super::{AuthResult, Connection, Context, fresh, selector};
use super::{
    SESSION_EXPIRED,
    courses::open_activities,
    requests::PAGE_CONCURRENCY,
    text::{module_id, visible_text},
    timestamp,
};
use futures_util::{StreamExt, stream};
use scraper::{ElementRef, Html};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};
use tauri::Url;

/// A forum page read longer ago than this is read again, whatever Moodle
/// says changed.
const FORUM_MAX_AGE: Duration = Duration::from_secs(30 * 60);
/// Asked from a minute before the last check, for clock differences.
const UPDATES_MARGIN: u64 = 60;
const POSTS_PER_COURSE: usize = 5;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomAnnouncements {
    posts: Vec<Announcement>,
    courses_checked: usize,
    complete: bool,
}

/// A forum page's announcements as last read, kept in memory only.
#[derive(Clone, Debug)]
pub(in crate::auth::apps) struct ForumCopy {
    /// When the page was read.
    read: Instant,
    /// Unix time Moodle last confirmed it unchanged (or it was read).
    checked: u64,
    posts: Vec<Announcement>,
}

#[cfg(test)]
impl ForumCopy {
    pub(in crate::auth::apps) fn empty_for_test(read: Instant) -> Self {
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

/// Moodle answered for the course and lists no discussion in the forum
/// since it began: the forum is empty, and its page has nothing to read.
fn never_posted(discussions: Option<&HashSet<u64>>, module: Option<u64>) -> bool {
    matches!((discussions, module), (Some(listed), Some(module)) if !listed.contains(&module))
}

/// The module id in a forum link such as `/mod/forum/view.php?id=12`.
pub(super) fn forum_module(path: &str) -> Option<u64> {
    let url = Url::parse("https://localhost").ok()?.join(path).ok()?;
    module_id(&url)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Announcement {
    id: u64,
    title: String,
    course: String,
    url: String,
    /// ISO 8601 time from the forum page, when it shows one.
    posted_at: Option<String>,
}

impl Connection {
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

/// The course's announcements forum: a forum named like one, or the first
/// forum in the course (Moodle puts the news forum first).
pub(super) fn outline_forum(state: &Value, origin: &Url) -> Option<String> {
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
    use super::super::testing::origin;
    use super::*;
    use serde_json::json;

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
}
