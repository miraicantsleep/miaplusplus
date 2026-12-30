//! The Android background check: every few hours, while the app is closed,
//! restore the saved sign-in, read classes, deadlines and materials, and plan
//! the same reminders the app would (src/lib/workspace/notify/notify.ts).
//!
//! The app writes the words and names it would use into a config
//! (src/lib/workspace/notify/background.ts), so a reminder planned here reads
//! exactly like one planned by the app, under the same key and id, and the
//! two replace each other rather than doubling. A shared fixture
//! (tests/fixtures/background-plan.json) holds both sides to that.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
/// `classLead` in notify.ts.
const CLASS_LEAD: i64 = 30 * MINUTE;
/// `deadlineLeads` in notify.ts, nearest first.
const DEADLINE_LEADS: [i64; 2] = [HOUR, 24 * HOUR];
/// `scheduleHorizon` in notify.ts.
const HORIZON: i64 = 7 * DAY;
/// `maxSeenMaterials` in notifications.svelte.ts.
const MAX_SEEN: usize = 2000;
/// Weekly classes are planned for this week and the next, as the app does.
const WEEKS: i64 = 2;
/// As in calendar/entries.ts: a class without an end, and a deadline.
const USUAL_LENGTH: i64 = 60 * 60_000;
const DUE_LENGTH: i64 = 30 * 60_000;
/// Lecture weeks in an ITS semester; MIA keeps the weekly timetable after it.
const LECTURE_WEEKS: f64 = 16.0;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Config {
    /// The account the app was signed in to; another account stays quiet.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub(crate) user: String,
    pub(crate) language: String,
    pub(crate) prefs: Prefs,
    pub(crate) text: Text,
    /// Classroom course names as the app shows them, by Classroom's name.
    #[serde(default)]
    pub(crate) course_names: HashMap<String, String>,
    /// Material ids already seen, or `None` before the app set a baseline.
    pub(crate) seen: Option<Vec<u64>>,
    /// For the phone's calendar; `None` while the student has that off.
    #[serde(default)]
    pub(crate) calendar: Option<CalendarConfig>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalendarConfig {
    deadlines: bool,
    due_title: String,
}

#[derive(Deserialize)]
pub(crate) struct Prefs {
    pub(crate) enabled: bool,
    pub(crate) classes: bool,
    pub(crate) deadlines: bool,
    pub(crate) materials: bool,
}

/// The app's message templates, already in the user's language.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Text {
    class_title: String,
    class_room: String,
    deadline_title: String,
    deadline_body: String,
    material_one: String,
    material_many: String,
    two: String,
    more: String,
    /// Activity labels by kind ("assign", "quiz", ...).
    activities: HashMap<String, String>,
    /// How far off a deadline is at each lead, by the lead in milliseconds.
    leads: HashMap<String, String>,
}

/// What the background check read; `None` where it could not.
pub(crate) struct Fetched {
    pub(crate) courses: Option<serde_json::Value>,
    /// The lecture week, 0 outside the lectures; `None` where MIA gives none.
    pub(crate) week: Option<f64>,
    pub(crate) timeline: Option<serde_json::Value>,
    pub(crate) submissions: Option<serde_json::Value>,
    pub(crate) materials: Option<serde_json::Value>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Planned {
    pub(crate) id: u32,
    pub(crate) key: String,
    pub(crate) at: i64,
    pub(crate) fire_at: i64,
    pub(crate) title: String,
    pub(crate) body: String,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Notice {
    pub(crate) id: u32,
    pub(crate) key: String,
    pub(crate) at: i64,
    pub(crate) title: String,
    pub(crate) body: String,
}

#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Plan {
    /// Every reminder to hold, replacing those held now; `None` leaves them
    /// as they are, when classes or deadlines could not be read.
    pub(crate) reminders: Option<Vec<Planned>>,
    /// New materials to announce now.
    pub(crate) notices: Vec<Notice>,
    /// The seen material ids from now on; `None` leaves them as they are.
    pub(crate) seen: Option<Vec<u64>>,
    /// What this check knows about the phone's calendar.
    pub(crate) calendar: Option<CalendarPlan>,
}

/// Part of what belongs in the phone's calendar: this week's and the next
/// one's classes, and all deadlines. `None` leaves a part as it is.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CalendarPlan {
    /// Anything that began before this stays as it is.
    from: i64,
    classes: Option<Vec<CalendarEntry>>,
    /// `timetableSlots` in calendar/entries.ts.
    slots: Vec<String>,
    deadlines: Option<Vec<CalendarEntry>>,
}

/// `CalendarEntry` in calendar/entries.ts.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct CalendarEntry {
    key: String,
    kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slot: Option<String>,
    title: String,
    start: i64,
    end: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    location: Option<String>,
    note: String,
}

#[derive(Deserialize)]
struct Course {
    nama_mk: String,
    nama_mk_en: Option<String>,
    kode_mk: String,
    kelas: String,
    jadwal_berulang: Vec<Slot>,
    jadwal_khusus: Vec<Slot>,
}

#[derive(Deserialize)]
struct Slot {
    nama_hari_en: Option<String>,
    nama_hari: Option<String>,
    tanggal: Option<String>,
    jam_mulai: Option<String>,
    #[serde(default)]
    jam_selesai: Option<String>,
    kode_ruang: Option<String>,
}

#[derive(Deserialize)]
struct Timeline {
    deadlines: Vec<Deadline>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Deadline {
    id: u64,
    title: String,
    course: String,
    #[serde(default)]
    url: String,
    due_at: i64,
    kind: String,
    submission: String,
    #[serde(default)]
    undated: bool,
    #[serde(default)]
    dateless: bool,
}

#[derive(Deserialize)]
struct Submissions {
    statuses: Vec<SubmissionStatus>,
    #[serde(default)]
    complete: bool,
}

#[derive(Deserialize)]
struct SubmissionStatus {
    id: u64,
    submission: String,
}

#[derive(Deserialize)]
struct Materials {
    courses: Vec<MaterialCourse>,
    complete: bool,
}

#[derive(Deserialize)]
struct MaterialCourse {
    id: u64,
    name: String,
    sections: Vec<MaterialSection>,
}

#[derive(Deserialize)]
struct MaterialSection {
    materials: Vec<Material>,
}

#[derive(Deserialize)]
struct Material {
    id: u64,
    name: String,
}

/// An agenda event, reduced to what a reminder or the phone's calendar needs.
struct Event {
    id: String,
    /// What the phone's calendar knows it by.
    key: String,
    /// The timetable slot of a class; empty for a deadline.
    slot: String,
    end: i64,
    url: String,
    class: bool,
    at: i64,
    title: String,
    course: String,
    time: String,
    location: Option<String>,
    activity: String,
    /// A deadline with something still to do: `stillOpen` in status.ts.
    open: bool,
    undated: bool,
}

/// Plans reminders and material notices from what was read, as of `now`.
pub(crate) fn plan(config: &Config, fetched: &Fetched, now: i64) -> Plan {
    let courses = fetched
        .courses
        .clone()
        .and_then(|value| serde_json::from_value::<Vec<Course>>(value).ok());
    let timeline = fetched
        .timeline
        .clone()
        .and_then(|value| serde_json::from_value::<Timeline>(value).ok());
    let submissions = fetched
        .submissions
        .clone()
        .and_then(|value| serde_json::from_value::<Submissions>(value).ok());
    let materials = fetched
        .materials
        .clone()
        .and_then(|value| serde_json::from_value::<Materials>(value).ok())
        .filter(|materials| materials.complete);

    let deadlines =
        timeline.map(|timeline| deadline_events(config, &timeline, submissions.as_ref()));
    let classes = courses
        .as_ref()
        .map(|courses| class_events(config, courses, fetched.week, jakarta_day(now)));

    let calendar = config.calendar.as_ref().map(|settings| {
        let from = jakarta_timestamp(jakarta_day(now), "00:00");
        CalendarPlan {
            from,
            // Without the week, classes could go on after the lectures.
            classes: classes
                .as_ref()
                .filter(|_| fetched.week.is_some())
                .map(|events| class_entries(events, from)),
            slots: timetable_slots(courses.as_deref().unwrap_or_default()),
            // Without every status, work that was handed in would come back.
            deadlines: deadlines
                .as_ref()
                .filter(|_| submissions.as_ref().is_some_and(|item| item.complete))
                .map(|events| deadline_entries(settings, events, from)),
        }
    });

    let reminders = classes.zip(deadlines).map(|(classes, mut events)| {
        if !config.prefs.enabled {
            return Vec::new();
        }
        events.extend(classes);
        planned(config, &events, now)
    });

    let (notices, seen) = match (materials, &config.seen) {
        (None, _) => (Vec::new(), None),
        // No baseline yet: the first read is quiet, as in the app.
        (Some(materials), None) => (Vec::new(), Some(remember(&[], &materials))),
        (Some(materials), Some(seen)) => {
            let notices = if config.prefs.enabled && config.prefs.materials {
                material_notices(config, &materials, seen, now)
            } else {
                Vec::new()
            };
            (notices, Some(remember(seen, &materials)))
        }
    };
    Plan {
        reminders,
        notices,
        seen,
        calendar,
    }
}

/// `timetableSlots` in calendar/entries.ts.
fn timetable_slots(courses: &[Course]) -> Vec<String> {
    let mut slots = Vec::new();
    let mut add = |slot: String| {
        if !slots.contains(&slot) {
            slots.push(slot);
        }
    };
    for course in courses {
        let name = format!("{}|{}", course.kode_mk, course.kelas);
        for slot in &course.jadwal_khusus {
            if let (Some(date), Some(time)) = (
                mia_date(slot.tanggal.as_deref()),
                mia_time(slot.jam_mulai.as_deref()),
            ) {
                add(format!("d|{name}|{}|{time}", format_day(date)));
            }
        }
        for slot in &course.jadwal_berulang {
            if let (Some(day), Some(time)) = (weekday_of(slot), mia_time(slot.jam_mulai.as_deref()))
            {
                add(format!("w|{name}|{day}|{time}"));
            }
        }
    }
    slots
}

/// `classEntries` in calendar/entries.ts, without exams.
fn class_entries(events: &[Event], from: i64) -> Vec<CalendarEntry> {
    let mut seen = HashSet::new();
    events
        .iter()
        .filter(|event| event.at >= from && seen.insert(&event.key))
        .map(|event| CalendarEntry {
            key: event.key.clone(),
            kind: "class".into(),
            slot: Some(event.slot.clone()),
            title: event.title.clone(),
            start: event.at,
            end: event.end,
            location: event.location.clone(),
            note: event.course.clone(),
        })
        .collect()
}

/// `deadlineEntries` in calendar/entries.ts.
fn deadline_entries(settings: &CalendarConfig, events: &[Event], from: i64) -> Vec<CalendarEntry> {
    if !settings.deadlines {
        return Vec::new();
    }
    events
        .iter()
        .filter(|event| event.at >= from && event.open && !event.undated)
        .map(|event| CalendarEntry {
            key: event.key.clone(),
            kind: "deadline".into(),
            slot: None,
            title: fill(&settings.due_title, &[("title", &event.title)]),
            start: event.at - DUE_LENGTH,
            end: event.at,
            location: None,
            note: [event.course.as_str(), event.url.as_str()]
                .into_iter()
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join("\n"),
        })
        .collect()
}

/// `assignmentEvents` for the dated timeline, with known statuses merged in.
/// Undated and finished work never gets a reminder, so it is not read.
fn deadline_events(
    config: &Config,
    timeline: &Timeline,
    submissions: Option<&Submissions>,
) -> Vec<Event> {
    let statuses: HashMap<u64, &str> = submissions
        .map(|item| {
            item.statuses
                .iter()
                .map(|status| (status.id, status.submission.as_str()))
                .collect()
        })
        .unwrap_or_default();
    let mut seen = HashSet::new();
    timeline
        .deadlines
        .iter()
        .filter(|item| !item.dateless && seen.insert(item.id))
        .map(|item| {
            let submission = statuses
                .get(&item.id)
                .copied()
                .unwrap_or(item.submission.as_str());
            let at = item.due_at * 1000;
            Event {
                id: format!("classroom-{}", item.id),
                key: format!("classroom-{}", item.id),
                slot: String::new(),
                end: at,
                url: item.url.clone(),
                class: false,
                at,
                title: item.title.clone(),
                course: config
                    .course_names
                    .get(&item.course)
                    .cloned()
                    .unwrap_or_else(|| item.course.clone()),
                time: jakarta_time(at),
                location: None,
                activity: item.kind.clone(),
                open: submission != "submitted" && submission != "nothing_to_submit",
                undated: item.undated,
            }
        })
        .collect()
}

/// `nearEvents`' classes, named as `CourseNames.event` names them: this week's
/// and the next one's, weekly ones only while there are lectures.
fn class_events(
    config: &Config,
    courses: &[Course],
    lecture_week: Option<f64>,
    today: i64,
) -> Vec<Event> {
    let monday = today - (weekday(today) + 6) % 7;
    let lectures = |ahead: i64| {
        lecture_week.is_none_or(|week| week > 0.0 && week + ahead as f64 <= LECTURE_WEEKS)
    };
    let mut events = Vec::new();
    for course in courses {
        let special: HashSet<String> = course
            .jadwal_khusus
            .iter()
            .map(|slot| {
                format!(
                    "{}T{}",
                    mia_date(slot.tanggal.as_deref()).map_or("undefined".into(), format_day),
                    mia_time(slot.jam_mulai.as_deref()).unwrap_or_else(|| "undefined".into())
                )
            })
            .collect();
        let title = class_title(
            &localized_name(
                &config.language,
                &course.nama_mk,
                course.nama_mk_en.as_deref(),
            ),
            &course.kelas,
        );
        for (kind, slots) in [
            ("dated", &course.jadwal_khusus),
            ("recurring", &course.jadwal_berulang),
        ] {
            for (index, slot) in slots.iter().enumerate() {
                let dates: Vec<Option<i64>> = if kind == "dated" {
                    vec![mia_date(slot.tanggal.as_deref())]
                } else {
                    match weekday_of(slot) {
                        Some(day) => (0..WEEKS)
                            .map(|week| lectures(week).then_some(monday + day + 7 * week))
                            .collect(),
                        None => Vec::new(),
                    }
                };
                let Some(time) = mia_time(slot.jam_mulai.as_deref()) else {
                    continue;
                };
                for (week, date) in dates.into_iter().enumerate() {
                    let Some(date) = date else { continue };
                    if kind == "recurring"
                        && special.contains(&format!("{}T{time}", format_day(date)))
                    {
                        continue;
                    }
                    let suffix = if week > 0 {
                        format!("-{week}")
                    } else {
                        String::new()
                    };
                    let name = format!("{}|{}", course.kode_mk, course.kelas);
                    let start = jakarta_timestamp(date, &time);
                    let end = mia_time(slot.jam_selesai.as_deref())
                        .map(|end| jakarta_timestamp(date, &end))
                        .filter(|end| *end > start)
                        .unwrap_or(start + USUAL_LENGTH);
                    events.push(Event {
                        key: format!("class|{name}|{}|{time}", format_day(date)),
                        slot: if kind == "dated" {
                            format!("d|{name}|{}|{time}", format_day(date))
                        } else {
                            format!("w|{name}|{}|{time}", (weekday(date) + 6) % 7)
                        },
                        end,
                        url: String::new(),
                        id: format!(
                            "mia-{}-{}-{kind}-{index}{suffix}",
                            course.kode_mk, course.kelas
                        ),
                        class: true,
                        at: start,
                        title: title.clone(),
                        course: course.kode_mk.clone(),
                        time: time.clone(),
                        location: slot.kode_ruang.clone().filter(|room| !room.is_empty()),
                        activity: String::new(),
                        open: true,
                        undated: false,
                    });
                }
            }
        }
    }
    events
}

/// `plannedNotices` in notify.ts.
fn planned(config: &Config, events: &[Event], now: i64) -> Vec<Planned> {
    let mut planned = Vec::new();
    for event in events {
        if event.at <= now {
            continue;
        }
        let leads: &[i64] = if event.class {
            if config.prefs.classes {
                &[CLASS_LEAD]
            } else {
                &[]
            }
        } else if !config.prefs.deadlines || event.undated || !event.open {
            &[]
        } else {
            &DEADLINE_LEADS
        };
        for &lead in leads {
            let fire_at = event.at - lead;
            if fire_at <= now || fire_at > now + HORIZON {
                continue;
            }
            let key = format!("{}@{}#{lead}", event.id, event.at);
            let (title, body) = wording(config, event, lead);
            planned.push(Planned {
                id: notice_id(&key),
                key,
                at: event.at,
                fire_at,
                title,
                body,
            });
        }
    }
    planned.sort_by_key(|item| item.fire_at);
    planned
}

fn wording(config: &Config, event: &Event, lead: i64) -> (String, String) {
    let text = &config.text;
    if event.class {
        let title = fill(
            &text.class_title,
            &[("title", &event.title), ("time", &event.time)],
        );
        let body = match &event.location {
            Some(room) => fill(
                &text.class_room,
                &[("room", room), ("course", &event.course)],
            ),
            None => format!("{}.", event.course),
        };
        return (title, body);
    }
    let activity = text
        .activities
        .get(&event.activity)
        .or_else(|| text.activities.get("other"))
        .cloned()
        .unwrap_or_default();
    let when = text
        .leads
        .get(&lead.to_string())
        .cloned()
        .unwrap_or_default();
    (
        fill(
            &text.deadline_title,
            &[("activity", &activity), ("when", &when)],
        ),
        fill(
            &text.deadline_body,
            &[
                ("title", &event.title),
                ("course", &event.course),
                ("time", &event.time),
            ],
        ),
    )
}

/// `newMaterialNotices` in notify.ts.
fn material_notices(config: &Config, data: &Materials, seen: &[u64], now: i64) -> Vec<Notice> {
    let seen: HashSet<u64> = seen.iter().copied().collect();
    let text = &config.text;
    let mut notices = Vec::new();
    for course in &data.courses {
        let mut added = HashSet::new();
        let fresh: Vec<&Material> = course
            .sections
            .iter()
            .flat_map(|section| &section.materials)
            .filter(|item| !seen.contains(&item.id) && added.insert(item.id))
            .collect();
        if fresh.is_empty() {
            continue;
        }
        let mut ids: Vec<u64> = fresh.iter().map(|item| item.id).collect();
        ids.sort_unstable();
        let key = format!(
            "material-{}-{}",
            course.id,
            ids.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
        );
        let name = config
            .course_names
            .get(&course.name)
            .cloned()
            .unwrap_or_else(|| course.name.clone());
        let (title, body) = match fresh.as_slice() {
            [only] => (
                fill(&text.material_one, &[("course", &name)]),
                only.name.clone(),
            ),
            [first, second] => (
                fill(&text.material_many, &[("count", "2"), ("course", &name)]),
                fill(
                    &text.two,
                    &[("first", &first.name), ("second", &second.name)],
                ),
            ),
            [first, rest @ ..] => (
                fill(
                    &text.material_many,
                    &[("count", &fresh.len().to_string()), ("course", &name)],
                ),
                fill(
                    &text.more,
                    &[("first", &first.name), ("rest", &rest.len().to_string())],
                ),
            ),
            [] => continue,
        };
        notices.push(Notice {
            id: notice_id(&key),
            key,
            at: now,
            title,
            body,
        });
    }
    notices
}

/// `rememberMaterials`: the seen ids, then every id read now, keeping the
/// most recent ones.
fn remember(seen: &[u64], data: &Materials) -> Vec<u64> {
    let mut known = HashSet::new();
    let mut ids: Vec<u64> = seen
        .iter()
        .copied()
        .chain(
            data.courses
                .iter()
                .flat_map(|course| &course.sections)
                .flat_map(|section| &section.materials)
                .map(|item| item.id),
        )
        .filter(|id| known.insert(*id))
        .collect();
    if ids.len() > MAX_SEEN {
        ids.drain(..ids.len() - MAX_SEEN);
    }
    ids
}

/// `translate`'s substitution: each `{name}` once, unknown ones kept.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('}');
        let name = close.map(|close| &after[..close]);
        match name.filter(|name| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        }) {
            Some(name) => {
                match values.iter().find(|(key, _)| *key == name) {
                    Some((_, value)) => out.push_str(value),
                    None => {
                        out.push('{');
                        out.push_str(name);
                        out.push('}');
                    }
                }
                rest = &after[name.len() + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `noticeId`: FNV-1a over UTF-16 code units, folded to 31 bits.
pub(crate) fn notice_id(key: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for unit in key.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    match hash >> 1 {
        0 => 1,
        id => id,
    }
}

/// `classTitle` in course-names.ts.
fn class_title(name: &str, section: &str) -> String {
    let title = name.trim();
    let letter = section.trim();
    if letter.is_empty()
        || section_ending(title).is_some_and(|end| end.eq_ignore_ascii_case(letter))
    {
        return title.to_owned();
    }
    format!("{title} ({letter})")
}

/// The section a name ends with, as in "Kalkulus (A)".
fn section_ending(title: &str) -> Option<&str> {
    let inner = title.trim_end().strip_suffix(')')?;
    let open = inner.rfind('(')?;
    let section = &inner[open + 1..];
    ((1..=4).contains(&section.len()) && section.chars().all(|c| c.is_ascii_alphanumeric()))
        .then_some(section)
}

/// `localizedName` in course-names.ts.
fn localized_name(language: &str, name: &str, english: Option<&str>) -> String {
    let name = name.trim();
    let english = english.map(str::trim).unwrap_or("");
    let preferred = if language == "en" { english } else { name };
    [preferred, name, english]
        .into_iter()
        .find(|value| !value.is_empty())
        .unwrap_or("")
        .to_owned()
}

const WEEKDAYS: [&[&str]; 7] = [
    &["monday", "senin"],
    &["tuesday", "selasa"],
    &["wednesday", "rabu"],
    &["thursday", "kamis"],
    &["friday", "jumat", "jum'at"],
    &["saturday", "sabtu"],
    &["sunday", "minggu", "ahad"],
];

const MONTHS: [&[&str]; 12] = [
    &["january", "januari"],
    &["february", "februari"],
    &["march", "maret"],
    &["april"],
    &["may", "mei"],
    &["june", "juni"],
    &["july", "juli"],
    &["august", "agustus"],
    &["september"],
    &["october", "oktober"],
    &["november"],
    &["december", "desember"],
];

/// Days from Monday (0) for a slot's day name, in English or Indonesian.
fn weekday_of(slot: &Slot) -> Option<i64> {
    let names = [&slot.nama_hari_en, &slot.nama_hari].map(|name| {
        name.as_deref()
            .map(|name| name.trim().to_lowercase())
            .unwrap_or_default()
    });
    WEEKDAYS
        .iter()
        .position(|day| names.iter().any(|name| day.contains(&name.as_str())))
        .map(|day| day as i64)
}

fn regex(cell: &'static OnceLock<regex::Regex>, pattern: &str) -> &'static regex::Regex {
    cell.get_or_init(|| regex::Regex::new(pattern).expect("a valid pattern"))
}

/// `miaDate` in data.ts, as days since 1970-01-01.
fn mia_date(value: Option<&str>) -> Option<i64> {
    static ISO: OnceLock<regex::Regex> = OnceLock::new();
    static NUMERIC: OnceLock<regex::Regex> = OnceLock::new();
    static NAMED: OnceLock<regex::Regex> = OnceLock::new();
    let text = value.unwrap_or("").trim();
    let iso = regex(&ISO, r"^([0-9]{4})-([0-9]{2})-([0-9]{2})(?:$|[ T])");
    let (year, month, day) = if let Some(parts) = iso.captures(text) {
        (
            parts[1].parse().ok()?,
            parts[2].parse().ok()?,
            parts[3].parse().ok()?,
        )
    } else if let Some(parts) =
        regex(&NUMERIC, r"^([0-9]{1,2})[/-]([0-9]{1,2})[/-]([0-9]{4})$").captures(text)
    {
        (
            parts[3].parse().ok()?,
            parts[2].parse().ok()?,
            parts[1].parse().ok()?,
        )
    } else {
        let parts =
            regex(&NAMED, r"^(?:\p{L}+,? )?([0-9]{1,2}) (\p{L}+) ([0-9]{4})$").captures(text)?;
        let name = parts[2].to_lowercase();
        let month = MONTHS
            .iter()
            .position(|names| names.contains(&name.as_str()))
            .map_or(0, |index| index as i64 + 1);
        (parts[3].parse().ok()?, month, parts[1].parse().ok()?)
    };
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

/// `miaTime` in data.ts: "HH:MM".
fn mia_time(value: Option<&str>) -> Option<String> {
    static TIME: OnceLock<regex::Regex> = OnceLock::new();
    let parts = regex(
        &TIME,
        r"^([01]?[0-9]|2[0-3])[:.]([0-5][0-9])(?::[0-5][0-9])?$",
    )
    .captures(value?.trim())?;
    Some(format!("{:0>2}:{}", &parts[1], &parts[2]))
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn format_day(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// 0 for Sunday, as `getUTCDay`.
fn weekday(days: i64) -> i64 {
    (days + 4).rem_euclid(7)
}

/// WIB is UTC+7 all year.
const WIB: i64 = 7 * HOUR;

/// `jakartaToday`, as days since 1970-01-01.
fn jakarta_day(now: i64) -> i64 {
    (now + WIB).div_euclid(DAY)
}

/// `formatJakartaTime`: "HH:MM" in WIB.
fn jakarta_time(at: i64) -> String {
    let minutes = (at + WIB).rem_euclid(DAY) / MINUTE;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// `Date.parse("${date}T${time}:00+07:00")`.
fn jakarta_timestamp(days: i64, time: &str) -> i64 {
    let (hours, minutes) = time.split_once(':').unwrap_or(("0", "0"));
    let hours: i64 = hours.parse().unwrap_or(0);
    let minutes: i64 = minutes.parse().unwrap_or(0);
    days * DAY + hours * HOUR + minutes * MINUTE - WIB
}

/// What one background check reports to the Android worker.
#[cfg(target_os = "android")]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    /// "ok", "signedOut" (the saved sign-in no longer works, so the check
    /// stays quiet), or "failed".
    status: &'static str,
    #[serde(flatten)]
    plan: Option<Plan>,
}

/// Runs one background check and reports it as JSON. Blocks until done.
#[cfg(target_os = "android")]
pub(crate) fn run(config: &str) -> String {
    let report = match serde_json::from_str::<Config>(config) {
        Ok(config) => match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime.block_on(check(&config)),
            Err(_) => Report {
                status: "failed",
                plan: None,
            },
        },
        Err(_) => Report {
            status: "failed",
            plan: None,
        },
    };
    serde_json::to_string(&report).unwrap_or_else(|_| r#"{"status":"failed"}"#.into())
}

#[cfg(target_os = "android")]
async fn check(config: &Config) -> Report {
    use super::apps::{self, App, Connection, Context};
    use tokio_util::sync::CancellationToken;

    let quiet = |status| Report { status, plan: None };
    let session = match super::storage::load() {
        Ok(Some(session)) => session,
        Ok(None) => return quiet("signedOut"),
        Err(error) if error == apps::LOGIN_REQUIRED => return quiet("signedOut"),
        Err(_) => return quiet("failed"),
    };
    let cancel = CancellationToken::new();
    // As when the app starts: the portal says whose sign-in this is.
    let user = match apps::portal_identity(&session, cancel.clone()).await {
        Ok(body) => match super::identity(&body)
            .ok()
            .and_then(|status| status.username)
        {
            Some(user) => user,
            None => return quiet("signedOut"),
        },
        Err(error) if error == apps::LOGIN_REQUIRED => return quiet("signedOut"),
        Err(_) => return quiet("failed"),
    };
    if !user.eq_ignore_ascii_case(&config.user) {
        return quiet("signedOut");
    }
    let (mia, classroom) = tokio::join!(
        Connection::connect(App::Mia, &session, &user, cancel.clone()),
        Connection::connect(App::Classroom, &session, &user, cancel.clone()),
    );
    let read = async {
        let Ok(mia) = mia else { return (None, None) };
        let context = Context::new(cancel.clone());
        let (courses, week) =
            tokio::join!(mia.mia_schedule(&context), mia.mia_teaching_week(&context));
        let courses = courses
            .ok()
            .and_then(|courses| serde_json::to_value(courses).ok());
        (courses, week.ok().flatten())
    };
    let classroom_reads = async {
        let Ok(classroom) = classroom else {
            return (None, None, None);
        };
        let timeline = classroom
            .classroom_timeline(true, &Context::new(cancel.clone()))
            .await
            .ok()
            .and_then(|timeline| serde_json::to_value(timeline).ok());
        let submissions = match &timeline {
            Some(timeline) => {
                let known: Vec<apps::classroom::KnownAssignment> = timeline["deadlines"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|item| matches!(item["kind"].as_str(), Some("assign" | "quiz")))
                    .filter_map(|item| {
                        serde_json::from_value(serde_json::json!({
                            "id": item["id"],
                            "url": item["url"],
                        }))
                        .ok()
                    })
                    .take(500)
                    .collect();
                classroom
                    .classroom_submissions(&known, &Context::new(cancel.clone()))
                    .await
                    .ok()
                    .and_then(|submissions| serde_json::to_value(submissions).ok())
            }
            None => None,
        };
        // Reading every course's materials is the heaviest part; skip it
        // when nothing would be announced.
        let materials = if config.prefs.enabled && config.prefs.materials {
            classroom
                .classroom_materials(&Context::new(cancel.clone()))
                .await
                .ok()
                .and_then(|materials| serde_json::to_value(materials).ok())
        } else {
            None
        };
        (timeline, submissions, materials)
    };
    let ((courses, week), (timeline, submissions, materials)) = tokio::join!(read, classroom_reads);
    let fetched = Fetched {
        courses,
        week,
        timeline,
        submissions,
        materials,
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64);
    Report {
        status: "ok",
        plan: Some(plan(config, &fetched, now)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Fixture {
        config: serde_json::Value,
        now: i64,
        courses: serde_json::Value,
        timeline: serde_json::Value,
        submissions: serde_json::Value,
        materials: serde_json::Value,
        expected: Expected,
    }

    #[derive(Deserialize)]
    struct Expected {
        reminders: Vec<Planned>,
        notices: Vec<Notice>,
        seen: Vec<u64>,
        calendar: CalendarPlan,
    }

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!("../../tests/fixtures/background-plan.json"))
            .expect("the shared fixture parses")
    }

    fn fetched(fixture: &Fixture) -> Fetched {
        Fetched {
            courses: Some(fixture.courses.clone()),
            week: Some(12.0),
            timeline: Some(fixture.timeline.clone()),
            submissions: Some(fixture.submissions.clone()),
            materials: Some(fixture.materials.clone()),
        }
    }

    #[test]
    fn plans_what_the_app_plans() {
        let fixture = fixture();
        let config: Config = serde_json::from_value(fixture.config.clone()).unwrap();
        let plan = plan(&config, &fetched(&fixture), fixture.now);
        assert_eq!(
            plan.reminders.as_deref(),
            Some(&fixture.expected.reminders[..])
        );
        assert_eq!(plan.notices, fixture.expected.notices);
        assert_eq!(plan.seen.as_deref(), Some(&fixture.expected.seen[..]));
        assert_eq!(plan.calendar, Some(fixture.expected.calendar));
    }

    #[test]
    fn leaves_the_calendar_alone_where_a_read_failed() {
        let fixture = fixture();
        let mut config: Config = serde_json::from_value(fixture.config.clone()).unwrap();
        let calendar = |config: &Config, change: &dyn Fn(&mut Fetched)| {
            let mut fetched = fetched(&fixture);
            change(&mut fetched);
            plan(config, &fetched, fixture.now).calendar
        };
        let whole = calendar(&config, &|_| ()).unwrap();
        assert!(whole.classes.is_some_and(|items| !items.is_empty()));
        assert!(whole.deadlines.is_some_and(|items| !items.is_empty()));
        for change in [
            (|fetched: &mut Fetched| fetched.courses = None) as fn(&mut Fetched),
            |fetched| fetched.week = None,
        ] {
            assert_eq!(calendar(&config, &change).unwrap().classes, None);
        }
        for change in [
            (|fetched: &mut Fetched| fetched.timeline = None) as fn(&mut Fetched),
            |fetched| fetched.submissions = None,
            |fetched| fetched.submissions.as_mut().unwrap()["complete"] = false.into(),
        ] {
            assert_eq!(calendar(&config, &change).unwrap().deadlines, None);
        }
        config.calendar.as_mut().unwrap().deadlines = false;
        assert_eq!(calendar(&config, &|_| ()).unwrap().deadlines, Some(vec![]));
        config.calendar = None;
        assert_eq!(calendar(&config, &|_| ()), None);
    }

    #[test]
    fn plans_no_weekly_classes_after_the_lectures() {
        let config: Config = serde_json::from_value(fixture().config).unwrap();
        let slot = |date: Option<&str>| {
            serde_json::json!({
                "nama_hari": "Senin", "nama_hari_en": "Monday", "tanggal": date,
                "jam_mulai": "07:00", "jam_selesai": "09:30", "kode_ruang": "IF-101",
            })
        };
        let courses: Vec<Course> = serde_json::from_value(serde_json::json!([{
            "nama_mk": "Basis Data", "nama_mk_en": null, "kode_mk": "IF1", "kelas": "A",
            "jadwal_berulang": [slot(None)],
            "jadwal_khusus": [slot(Some("2026-12-31"))],
        }]))
        .unwrap();
        let today = days_from_civil(2026, 12, 30);
        let planned = |week| {
            class_events(&config, &courses, week, today)
                .into_iter()
                .map(|event| event.id)
                .collect::<Vec<_>>()
        };
        let dated = "mia-IF1-A-dated-0";
        let (this, next) = ("mia-IF1-A-recurring-0", "mia-IF1-A-recurring-0-1");
        assert_eq!(planned(Some(15.0)), [dated, this, next]);
        assert_eq!(planned(Some(16.0)), [dated, this]);
        assert_eq!(planned(Some(17.0)), [dated]);
        assert_eq!(planned(Some(0.0)), [dated]);
        assert_eq!(planned(None), [dated, this, next]);
    }

    #[test]
    fn leaves_reminders_alone_when_a_read_failed() {
        let fixture = fixture();
        let config: Config = serde_json::from_value(fixture.config.clone()).unwrap();
        let mut fetched = fetched(&fixture);
        fetched.courses = None;
        assert_eq!(plan(&config, &fetched, fixture.now).reminders, None);
        let mut fetched = self::fetched(&fixture);
        fetched.timeline = None;
        assert_eq!(plan(&config, &fetched, fixture.now).reminders, None);
    }

    #[test]
    fn first_materials_read_is_quiet() {
        let fixture = fixture();
        let mut value = fixture.config.clone();
        value["seen"] = serde_json::Value::Null;
        let config: Config = serde_json::from_value(value).unwrap();
        let plan = plan(&config, &fetched(&fixture), fixture.now);
        assert!(plan.notices.is_empty());
        assert!(plan.seen.is_some_and(|seen| !seen.is_empty()));
    }

    #[test]
    fn incomplete_materials_change_nothing() {
        let fixture = fixture();
        let config: Config = serde_json::from_value(fixture.config.clone()).unwrap();
        let mut fetched = fetched(&fixture);
        if let Some(materials) = fetched.materials.as_mut() {
            materials["complete"] = false.into();
        }
        let plan = plan(&config, &fetched, fixture.now);
        assert!(plan.notices.is_empty());
        assert_eq!(plan.seen, None);
    }

    #[test]
    fn notifications_off_cancels_every_reminder() {
        let fixture = fixture();
        let mut value = fixture.config.clone();
        value["prefs"]["enabled"] = false.into();
        let config: Config = serde_json::from_value(value).unwrap();
        let plan = plan(&config, &fetched(&fixture), fixture.now);
        assert_eq!(plan.reminders, Some(Vec::new()));
        assert!(plan.notices.is_empty());
    }

    #[test]
    fn reads_mia_dates_and_times_like_the_app() {
        assert_eq!(
            mia_date(Some("2026-12-10")).map(format_day).as_deref(),
            Some("2026-12-10")
        );
        assert_eq!(
            mia_date(Some("2026-12-10 07:30:00"))
                .map(format_day)
                .as_deref(),
            Some("2026-12-10")
        );
        assert_eq!(
            mia_date(Some("10/12/2026")).map(format_day).as_deref(),
            Some("2026-12-10")
        );
        assert_eq!(
            mia_date(Some("Kamis, 10 Desember 2026"))
                .map(format_day)
                .as_deref(),
            Some("2026-12-10")
        );
        assert_eq!(mia_date(Some("2026-02-30")), None);
        assert_eq!(mia_date(Some("10 Smarch 2026")), None);
        assert_eq!(mia_date(None), None);
        assert_eq!(mia_time(Some("7.30")).as_deref(), Some("07:30"));
        assert_eq!(mia_time(Some("13:00:00")).as_deref(), Some("13:00"));
        assert_eq!(mia_time(Some("24:00")), None);
    }

    #[test]
    fn fills_templates_once() {
        assert_eq!(
            fill("{a} and {b}", &[("a", "{b}"), ("b", "x")]),
            "{b} and x"
        );
        assert_eq!(fill("{missing} {", &[]), "{missing} {");
        assert_eq!(notice_id(""), 0x811c_9dc5 >> 1);
    }

    #[test]
    fn titles_classes_once() {
        assert_eq!(class_title("Kalkulus (A)", "a"), "Kalkulus (A)");
        assert_eq!(class_title("Kalkulus", "A"), "Kalkulus (A)");
        assert_eq!(class_title(" Kalkulus ", " "), "Kalkulus");
    }
}
