//! A Classroom that answers from the test itself.
use super::super::{Connection, Context, stand_in};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::Url;

pub(super) fn origin() -> Url {
    Url::parse("https://classroom.its.ac.id/").unwrap()
}

pub(super) fn context() -> Context {
    Context::new(tokio_util::sync::CancellationToken::new())
}

/// A Classroom that gives each page as a status with headers, and a body.
/// Also the pages it was asked for.
pub(super) fn classroom(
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
pub(super) fn courses_asked(body: &str) -> Vec<u64> {
    let calls: Vec<Value> = serde_json::from_str(body).unwrap();
    calls
        .iter()
        .map(|call| call["args"]["courseid"].as_u64().unwrap())
        .collect()
}

/// Moodle's reply to a call that failed, after which it answers no more.
pub(super) fn exception() -> Value {
    json!({ "error": true, "exception": { "errorcode": "invalidrecord" } })
}

/// A format state shaped like Classroom's: ids as strings, sections
/// listing their modules in order.
pub(super) fn course_state() -> Value {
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

pub(super) fn calendar_month(id: u64) -> Value {
    json!({"error": false, "data": {"weeks": [{"days": [{"events": [{
        "id": id, "name": "Quiz", "eventtype": "close", "timestart": 123,
        "url": "/mod/quiz/view.php?id=4"
    }]}]}]}})
}
