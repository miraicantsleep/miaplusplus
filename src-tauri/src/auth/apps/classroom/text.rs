//! Names, links and dates as Moodle writes them.
use super::{DAY, WIB_OFFSET};
use scraper::{ElementRef, Html, Node};
use serde_json::Value;
use tauri::Url;

/// Moodle sends ids in its format state as strings or numbers.
pub(super) fn id_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// The `id` of a canonical Classroom activity link.
pub(super) fn module_id(url: &Url) -> Option<u64> {
    url.query_pairs()
        .find(|(key, _)| key == "id")?
        .1
        .parse()
        .ok()
}

pub(super) fn plain_text(text: &str) -> String {
    Html::parse_fragment(text)
        .root_element()
        .text()
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The title as Classroom displays it, including the section when supplied.
pub(super) fn course_name(text: &str) -> String {
    plain_text(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text a sighted reader sees: skips Moodle's screen-reader-only spans and
/// collapses whitespace.
pub(super) fn visible_text(element: ElementRef) -> String {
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

/// "Wednesday, 18 November 2026, 12:00 AM" (time optional, 12- or 24-hour,
/// English or Indonesian month) to a Unix timestamp in Jakarta time.
pub(super) fn parse_moodle_date(text: &str) -> Option<u64> {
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

#[cfg(test)]
mod tests {
    use super::super::testing::origin;
    use super::*;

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
}
