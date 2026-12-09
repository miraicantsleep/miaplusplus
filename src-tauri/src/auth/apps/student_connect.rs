use super::selector;
use super::{AuthResult, Connection, Context, fresh, read_body_with_limit};
use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, Instant};
use tauri::Url;

pub(in crate::auth) const SESSION_EXPIRED: &str =
    "The Kemahasiswaan session expired. Reconnect and try again.";
/// How long the `/beranda` HTML captured during connect can be reused.
const CONNECT_HOME_TTL: Duration = Duration::from_secs(60);

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkemProgress {
    credits: Option<f64>,
    target: Option<f64>,
    ipk: Option<f64>,
    complete: Option<bool>,
    current_semester: Option<u32>,
    semesters: Vec<SkemSemester>,
    application_url: Option<String>,
    /// "Status Kelulusan SKEM Anda": each graduation requirement and
    /// whether it is met, as Kemahasiswaan reports it.
    requirements: Vec<SkemRequirement>,
    /// "Rencana SKEM / Konversi": the plan for the current semester, which
    /// is separate from that semester's application.
    plan: Option<SkemPlan>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SkemPlan {
    status: PlanStatus,
    semester: Option<u32>,
    activities: Option<u32>,
    url: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum PlanStatus {
    NotStarted,
    Submitted,
    Approved,
    Unknown,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SkemRequirement {
    label: String,
    /// Kemahasiswaan's explanation, when it gives one.
    hint: Option<String>,
    met: bool,
}

/// The parts of `skem-statistic` MIA++ uses. Identity fields are ignored.
#[derive(Deserialize)]
struct SkemStatistic {
    status: Option<String>,
    data: Option<SkemStatisticData>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkemStatisticData {
    #[serde(rename = "status_kelulusan_skem")]
    status_kelulusan_skem: Option<Value>,
    #[serde(default)]
    kumpulan_syarat_kelulusan_skem: serde_json::Map<String, Value>,
    total_kredit_skem_akumulasi: Option<f64>,
    total_kredit_skem_yang_harus_dicapai: Option<f64>,
    ip_skem_akumulasi: Option<f64>,
}

#[derive(Serialize)]
struct SkemSemester {
    semester: u32,
    status: ApplicationStatus,
    credits: Option<f64>,
    ip: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ApplicationStatus {
    NotStarted,
    /// Created but not yet sent for approval ("Belum diajukan").
    NotSubmitted,
    Unavailable,
    InReview,
    Approved,
    Returned,
    Incomplete,
    Unknown,
}

impl Connection {
    pub(in crate::auth) async fn skem_progress(
        &self,
        context: &Context,
    ) -> AuthResult<SkemProgress> {
        let prewarmed = self
            .memo
            .lock()
            .unwrap()
            .skem_home
            .take()
            .filter(|(at, _)| fresh(*at, Instant::now(), CONNECT_HOME_TTL))
            .map(|(_, body)| body);
        let home = match prewarmed {
            Some(body) => body,
            None => self.skem_page(self.url("/beranda"), context).await?,
        };
        let (mut progress, links) = parse_home(&home, &self.origin);
        let HomeLinks { application, plan } = links;
        // The home page's status card is filled from this endpoint.
        let statistic = student_id(&home).map(|id| {
            let mut url = self.url("/skem/mahasiswa/skem-statistic");
            url.query_pairs_mut().append_pair("id_mhs", &id);
            url
        });
        progress.application_url = application.as_ref().map(ToString::to_string);
        let (statistic, application, plan_page) = tokio::join!(
            self.skem_optional_page(statistic, context),
            self.skem_optional_page(application, context),
            self.skem_optional_page(plan.clone(), context),
        );
        context.check()?;
        // Kemahasiswaan also redirects pages a student may not use, such as
        // the SKEM plan for a new master's student. Only when the home page
        // redirects too has the session expired; HEAD avoids re-downloading HTML.
        if [&statistic, &application, &plan_page]
            .iter()
            .any(|page| matches!(page, Optional::Redirected))
        {
            self.skem_head_alive(context).await?;
        }
        let [statistic, application, plan_page] =
            [statistic, application, plan_page].map(Optional::page);
        if let (Some(body), Some(url)) = (plan_page, plan) {
            progress.plan = parse_plan(&body, &url);
        }
        if let Some(body) = statistic {
            apply_statistic(&mut progress, &body);
        }
        if let Some(body) = application {
            let document = Html::parse_document(&body);
            let detail = parse_progress(&document);
            progress.credits = detail.credits.or(progress.credits);
            progress.target = detail.target.or(progress.target);
            progress.ipk = detail.ipk.or(progress.ipk);
            progress.complete = detail.complete.or(progress.complete);
            progress.current_semester = detail.current_semester.or(progress.current_semester);
            progress.semesters = parse_semesters(&document);
        }
        if progress.credits.is_none()
            && progress.ipk.is_none()
            && progress.complete.is_none()
            && progress.semesters.is_empty()
            && progress.requirements.is_empty()
            && progress.application_url.is_none()
        {
            return Err("SKEM figures are unavailable here. View them in Kemahasiswaan.".into());
        }
        Ok(progress)
    }

    async fn skem_optional_page(&self, url: Option<Url>, context: &Context) -> Optional {
        let Some(url) = url else {
            return Optional::Missing;
        };
        match self.skem_page(url, context).await {
            Ok(body) => Optional::Page(body),
            Err(error) if error == SESSION_EXPIRED => Optional::Redirected,
            Err(_) => Optional::Missing,
        }
    }

    async fn skem_head_alive(&self, context: &Context) -> AuthResult<()> {
        let response = self
            .read_request(
                self.client
                    .head(self.url("/beranda"))
                    .header("Referer", self.origin.as_str()),
                context,
            )
            .await?;
        if response.status().is_redirection() || response.status().as_u16() == 401 {
            return Err(SESSION_EXPIRED.into());
        }
        if !response.status().is_success() {
            return Err("Kemahasiswaan could not load SKEM. Please try again.".into());
        }
        Ok(())
    }

    async fn skem_page(&self, url: Url, context: &Context) -> AuthResult<String> {
        let response = self.get(url, context).await?;
        if response.status().is_redirection() || response.status().as_u16() == 401 {
            return Err(SESSION_EXPIRED.into());
        }
        if !response.status().is_success() {
            return Err("Kemahasiswaan could not load SKEM. Please try again.".into());
        }
        read_body_with_limit(response, context, 1024 * 1024).await
    }
}

/// A page the SKEM figures can do without.
enum Optional {
    Page(String),
    /// Sent elsewhere: not available to this student, or the session expired.
    Redirected,
    Missing,
}

impl Optional {
    fn page(self) -> Option<String> {
        match self {
            Self::Page(body) => Some(body),
            Self::Redirected | Self::Missing => None,
        }
    }
}

/// The student id the home page passes to its SKEM statistic request.
fn student_id(body: &str) -> Option<String> {
    let marker = "let id_mhs = \"";
    let start = body.find(marker)? + marker.len();
    let id = &body[start..start + body[start..].find('"')?];
    (!id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .then(|| id.to_owned())
}

/// Requirements and totals from `skem-statistic`. Labels arrive as HTML
/// with a tooltip; they become plain text plus an optional hint.
fn apply_statistic(progress: &mut SkemProgress, body: &str) {
    let Ok(statistic) = serde_json::from_str::<SkemStatistic>(body) else {
        return;
    };
    if statistic.status.as_deref() != Some("ok") {
        return;
    }
    let Some(data) = statistic.data else {
        return;
    };
    progress.requirements = data
        .kumpulan_syarat_kelulusan_skem
        .iter()
        .filter_map(|(label, met)| {
            let fragment = Html::parse_fragment(label);
            let text = fragment
                .root_element()
                .text()
                .flat_map(str::split_whitespace)
                .collect::<Vec<_>>()
                .join(" ");
            let hint = fragment
                .select(selector("[title]"))
                .find_map(|el| el.value().attr("title"))
                .map(|t| t.trim().to_owned())
                .filter(|t| !t.is_empty());
            (!text.is_empty()).then(|| SkemRequirement {
                label: text,
                hint,
                met: flag(met).unwrap_or(false),
            })
        })
        .collect();
    let passed = data.status_kelulusan_skem.as_ref().and_then(flag);
    progress.complete = progress.complete.or(passed);
    progress.credits = progress.credits.or(data.total_kredit_skem_akumulasi);
    progress.target = progress
        .target
        .or(data.total_kredit_skem_yang_harus_dicapai);
    progress.ipk = progress.ipk.or(data.ip_skem_akumulasi);
}

/// Kemahasiswaan writes yes/no as `true`, `1` or `"1"` depending on the field.
fn flag(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => n.as_i64().map(|n| n == 1),
        Value::String(s) => match s.trim().to_lowercase().as_str() {
            "1" | "true" => Some(true),
            "0" | "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn normalize(element: ElementRef<'_>) -> String {
    element
        .text()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Normalizes an element's text, returning `None` as soon as the normalized
/// text exceeds `max_bytes`, avoiding huge allocations on container `<div>`s.
fn normalize_bounded(element: ElementRef<'_>, max_bytes: usize) -> Option<String> {
    let mut out = String::new();
    for piece in element.text() {
        for word in piece.split_whitespace() {
            let need = word.len() + usize::from(!out.is_empty());
            if out.len() + need > max_bytes {
                return None;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            for ch in word.chars() {
                for lower in ch.to_lowercase() {
                    out.push(lower);
                }
            }
        }
    }
    Some(out)
}

/// The home page's links to the SKEM applications and the SKEM plan.
struct HomeLinks {
    application: Option<Url>,
    plan: Option<Url>,
}

fn parse_home(body: &str, origin: &Url) -> (SkemProgress, HomeLinks) {
    let document = Html::parse_document(body);
    let links = selector("a[href]");
    // Only plain same-origin SKEM pages are followed.
    let find = |names: &[&str]| {
        document.select(links).find_map(|link| {
            let text = normalize_bounded(link, 48)?;
            if !names.contains(&text.as_str()) {
                return None;
            }
            let url = origin.join(link.attr("href")?).ok()?;
            (url.origin() == origin.origin()
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none()
                && url.path().to_ascii_lowercase().contains("skem"))
            .then_some(url)
        })
    };
    let links = HomeLinks {
        application: find(&["ajuan skem", "skem applications", "skem application"]),
        plan: find(&[
            "rencana skem / konversi",
            "rencana skem/konversi",
            "rencana skem",
            "skem plan / conversion",
            "skem plan",
        ]),
    };
    (parse_progress(&document), links)
}

/// The current semester's plan from "Rencana SKEM / Konversi". Only states
/// the page states outright are reported; anything else is `Unknown`.
fn parse_plan(body: &str, url: &Url) -> Option<SkemPlan> {
    let document = Html::parse_document(body);
    let page = normalize(document.root_element());
    if !page.contains("rencana skem") && !page.contains("skem plan") {
        return None;
    }
    let alerts: Vec<String> = document
        .select(selector(".alert, [role=alert]"))
        .map(normalize)
        .collect();
    let cancellable = document.select(selector("form[action]")).any(|form| {
        form.value()
            .attr("action")
            .is_some_and(|action| action.contains("batalkan-pengajuan"))
    });
    let labels = selector("span, small, label, dt, th");
    let activities = document.select(labels).find_map(|label| {
        let text = normalize_bounded(label, 48)?;
        matches!(
            text.trim_end_matches(':'),
            "jumlah ajuan rencana kegiatan" | "planned activities"
        )
        .then(|| nearby_value(label, &text, |value| value.parse::<u32>().ok()))
        .flatten()
    });
    let approved = alerts
        .iter()
        .any(|alert| alert.contains("rencana") && alert.contains("telah disetujui"));
    let submitted = cancellable
        || alerts
            .iter()
            .any(|alert| alert.contains("rencana") && alert.contains("telah diajukan"));
    let status = if approved {
        PlanStatus::Approved
    } else if submitted {
        PlanStatus::Submitted
    } else if activities == Some(0) {
        PlanStatus::NotStarted
    } else {
        PlanStatus::Unknown
    };
    Some(SkemPlan {
        status,
        semester: parse_progress(&document).current_semester,
        activities,
        url: url.to_string(),
    })
}

fn parse_progress(document: &Html) -> SkemProgress {
    let labels = selector("label, span, p, small, b, strong, div, dt, th, td");
    let mut progress = SkemProgress::default();
    for element in document.select(labels) {
        let Some(text) = normalize_bounded(element, 48) else {
            continue;
        };
        match text.trim_end_matches(':') {
            "semester saat ini" | "current semester" => {
                progress.current_semester = progress.current_semester.or_else(|| {
                    nearby_value(element, &text, |text| {
                        text.parse::<u32>().ok().filter(|n| *n > 0)
                    })
                });
            }
            "jumlah kredit yang sudah dicapai" | "kredit yang sudah dicapai" | "credits earned" => {
                progress.credits = progress
                    .credits
                    .or_else(|| nearby_value(element, &text, skem_number));
            }
            "jumlah kredit yang harus dicapai"
            | "kredit yang harus dicapai"
            | "required credits" => {
                progress.target = progress
                    .target
                    .or_else(|| nearby_value(element, &text, skem_number));
            }
            "ipk skem" | "skem gpa" => {
                progress.ipk = progress.ipk.or_else(|| {
                    nearby_value(element, &text, |text| {
                        skem_number(text).filter(|value| *value <= 4.0)
                    })
                });
            }
            "status kelulusan" | "graduation status" => {
                progress.complete = progress.complete.or_else(|| {
                    nearby_value(element, &text, |value| match value {
                        "belum lulus" | "not yet passed" | "not completed" => Some(false),
                        "lulus" | "passed" | "completed" => Some(true),
                        _ => None,
                    })
                });
            }
            _ => {}
        }
    }
    progress
}

fn semester_number(element: ElementRef<'_>) -> Option<u32> {
    let label = normalize_bounded(element, 24)?;
    label
        .strip_prefix("semester ")?
        .parse()
        .ok()
        .filter(|n| *n > 0)
}

fn parse_semesters(document: &Html) -> Vec<SkemSemester> {
    let headings =
        selector("h1, h2, h3, h4, h5, h6, p, span, small, b, strong, div, label, dt, th, td");
    let mut semesters = std::collections::BTreeMap::new();
    for heading in document.select(headings) {
        let Some(semester) = semester_number(heading) else {
            continue;
        };
        let cards: Vec<_> = std::iter::successors(Some(*heading), |node| node.parent())
            .take(6)
            .filter_map(ElementRef::wrap)
            .take_while(|card| {
                !card
                    .select(headings)
                    .filter_map(semester_number)
                    .any(|other| other != semester)
            })
            .collect();
        let status = cards.iter().find_map(|card| card_status(*card, headings));
        let read_number = |label: &str| {
            cards.iter().find_map(|card| {
                card.select(headings).find_map(|field| {
                    let text = normalize_bounded(field, 32)?;
                    (text.trim_end_matches(':') == label)
                        .then(|| nearby_value(field, &text, skem_number))
                        .flatten()
                })
            })
        };
        let credits = read_number("total produk skem");
        let ip = read_number("ip skem").filter(|value| *value <= 4.0);
        let item = SkemSemester {
            semester,
            status: status.unwrap_or(ApplicationStatus::Unknown),
            credits,
            ip,
        };
        if matches!(item.status, ApplicationStatus::Unknown) {
            semesters.entry(semester).or_insert(item);
        } else {
            semesters.insert(semester, item);
        }
    }
    semesters.into_values().collect()
}

/// One semester card's application status. The card's "Ajuan:" field is the
/// application's own state and wins; its "Lulus:" field only says whether the
/// semester's result passes, so it never stands in for approval.
fn card_status(card: ElementRef<'_>, fields: &Selector) -> Option<ApplicationStatus> {
    let text = normalize(card);
    if text.contains("ajuan ini tidak bisa digunakan") {
        return Some(ApplicationStatus::Unavailable);
    }
    let field = |name: &str| -> Vec<String> {
        let mut values: Vec<String> = card
            .select(fields)
            .filter_map(|element| {
                normalize(element)
                    .strip_prefix(name)
                    .map(|value| value.trim().to_owned())
            })
            .filter(|value| !value.is_empty())
            .collect();
        values.sort();
        values.dedup();
        values
    };
    let application = field("ajuan:");
    if !application.is_empty() {
        // Two different answers for one card are a conflict, never a guess.
        let [value] = application.as_slice() else {
            return Some(ApplicationStatus::Unknown);
        };
        let passed = match field("lulus:").as_slice() {
            [value] if value == "belum lulus" => Some(false),
            [value] if value == "lulus" => Some(true),
            _ => None,
        };
        return Some(match (application_status(value), passed) {
            (ApplicationStatus::Approved, Some(false)) => ApplicationStatus::Incomplete,
            (status, _) => status,
        });
    }
    if text.contains("belum dibuat") || text.contains("not yet created") {
        return Some(ApplicationStatus::NotStarted);
    }
    // Without the detail fields, the card's one-line headline.
    card.select(fields)
        .find_map(|element| match normalize(element).as_str() {
            "belum diajukan" | "not submitted" => Some(ApplicationStatus::NotSubmitted),
            "lulus" | "disetujui" | "telah disetujui" | "approved" => {
                Some(ApplicationStatus::Approved)
            }
            "belum lulus" | "not yet passed" => Some(ApplicationStatus::Incomplete),
            "ditolak" | "perlu revisi" | "revisi" | "rejected" => Some(ApplicationStatus::Returned),
            "diajukan"
            | "telah diajukan"
            | "diproses"
            | "menunggu persetujuan"
            | "submitted"
            | "in review" => Some(ApplicationStatus::InReview),
            _ => None,
        })
}

/// Kemahasiswaan's "Ajuan:" wording, as seen on the applications page.
fn application_status(value: &str) -> ApplicationStatus {
    match value {
        "telah disetujui" | "disetujui" | "approved" => ApplicationStatus::Approved,
        "belum diajukan" | "not submitted" | "not yet submitted" => ApplicationStatus::NotSubmitted,
        "belum dibuat" | "not yet created" => ApplicationStatus::NotStarted,
        _ if value.contains("ditolak")
            || value.contains("revisi")
            || value.contains("rejected") =>
        {
            ApplicationStatus::Returned
        }
        _ if value.starts_with("menunggu")
            || matches!(
                value,
                "diajukan"
                    | "telah diajukan"
                    | "diproses"
                    | "sedang diproses"
                    | "submitted"
                    | "in review"
            ) =>
        {
            ApplicationStatus::InReview
        }
        _ => ApplicationStatus::Unknown,
    }
}

fn nearby_value<T>(
    element: ElementRef<'_>,
    label: &str,
    parse: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    // The label and value can be adjacent or wrapped together in a card.
    for node in std::iter::successors(Some(*element), |node| node.parent()).take(3) {
        if let Some(value) = node
            .next_siblings()
            .find_map(ElementRef::wrap)
            .and_then(|next| parse(&normalize(next)))
        {
            return Some(value);
        }
        if let Some(value) = ElementRef::wrap(node).and_then(|container| {
            normalize(container)
                .strip_prefix(label)
                .and_then(|tail| parse(tail.trim()))
        }) {
            return Some(value);
        }
    }
    None
}

fn skem_number(text: &str) -> Option<f64> {
    let value = text.replace(',', ".").parse::<f64>().ok()?;
    (value.is_finite() && value >= 0.0).then_some(value)
}

#[cfg(test)]
mod tests {

    #[test]
    fn skem_statistic_lists_requirements_as_plain_text() {
        let body = serde_json::json!({
            "status": "ok",
            "data": {
                "nama": "Student", "nrp": "5025",
                "status_kelulusan_skem": 0,
                "totalKreditSkemAkumulasi": 127.02,
                "totalKreditSkemYangHarusDicapai": 100,
                "ipSkemAkumulasi": 3.51,
                "kumpulanSyaratKelulusanSkem": {
                    "<span style='display: inline-flex'>Memiliki minimal 2 buah kegiatan olahraga<i class='fas' title='Portofolio olahraga yang telah diajukan'></i></span>": false,
                    "Total semester minimum 6 semester": true
                }
            }
        })
        .to_string();
        let mut progress = SkemProgress::default();
        apply_statistic(&mut progress, &body);
        assert_eq!(progress.complete, Some(false));
        assert_eq!(progress.credits, Some(127.02));
        assert_eq!(progress.requirements.len(), 2);
        let sport = progress
            .requirements
            .iter()
            .find(|r| r.label.contains("olahraga"))
            .unwrap();
        assert_eq!(sport.label, "Memiliki minimal 2 buah kegiatan olahraga");
        assert_eq!(
            sport.hint.as_deref(),
            Some("Portofolio olahraga yang telah diajukan")
        );
        assert!(!sport.met);
        let mut untouched = SkemProgress::default();
        apply_statistic(&mut untouched, r#"{"status":"error"}"#);
        assert!(untouched.requirements.is_empty());
    }

    #[test]
    fn skem_requirements_keep_their_order_and_any_flag_form() {
        let body = r#"{"status":"ok","data":{"kumpulanSyaratKelulusanSkem":{
            "Zeta lomba": 1, "Alpha seminar": "0", "Mid PKM": "1", "Beta olahraga": true
        }}}"#;
        let mut progress = SkemProgress::default();
        apply_statistic(&mut progress, body);
        let seen: Vec<_> = progress
            .requirements
            .iter()
            .map(|r| (r.label.as_str(), r.met))
            .collect();
        assert_eq!(
            seen,
            [
                ("Zeta lomba", true),
                ("Alpha seminar", false),
                ("Mid PKM", true),
                ("Beta olahraga", true),
            ]
        );
        let mut untouched = SkemProgress::default();
        apply_statistic(&mut untouched, r#"{"status":"error"}"#);
        assert!(untouched.requirements.is_empty());
    }

    #[test]
    fn student_id_is_read_only_when_safe() {
        assert_eq!(
            student_id(r#"<script> let id_mhs = "4C69-AB12"; </script>"#).as_deref(),
            Some("4C69-AB12")
        );
        assert_eq!(student_id(r#"let id_mhs = "../x?y";"#), None);
        assert_eq!(student_id("no id here"), None);
    }

    use super::*;

    #[test]
    fn skem_uses_earned_credits_and_ignores_requirement_thresholds() {
        let origin = Url::parse("https://kemahasiswaan.its.ac.id/").unwrap();
        let (progress, link) = parse_home(
            r#"
            <a href="https://example.org/skem">Ajuan SKEM</a>
            <a href="/skem/ajuan">Ajuan SKEM</a>
            <div><small>Status kelulusan</small><div>Belum lulus</div></div>
            <div><span>Jumlah kredit yang harus dicapai</span><b>100</b></div>
            <div><span>Jumlah kredit yang sudah dicapai</span><b>0</b></div>
            <div><span><small>IPK SKEM</small></span><b>3,20</b></div>
        "#,
            &origin,
        );
        assert_eq!(progress.credits, Some(0.0));
        assert_eq!(progress.target, Some(100.0));
        assert_eq!(progress.ipk, Some(3.2));
        assert_eq!(progress.complete, Some(false));
        assert_eq!(link.application.unwrap().path(), "/skem/ajuan");
        assert!(link.plan.is_none());
    }

    /// Sanitised from Kemahasiswaan's applications page: each card has a
    /// headline, then "Lulus:" (the result) and "Ajuan:" (the application).
    fn real_card(semester: u32, headline: &str, lulus: &str, ajuan: &str) -> String {
        format!(
            r##"<div class="col-sm-12 col-lg-4 mg-b-10"><div class="card bg-white ht-100p">
            <div class="card-body d-flex"><div class="wd-100p">
            <div class="rounded-its op-6"><i class="far fa-lg fa-circle"></i></div>
            <h5 class="tx-montserrat tx-medium mg-b-0">Semester {semester}<span class="tx-color-03"></span></h5>
            <div style="min-height: 90px"><span class="tx-13 tx-gray-700">{headline}</span>
            <div class="collapse mg-t-10"><div class="bd bg-gray-100"><div class="row row-xs"><div class="col-12">
            <span class="tx-10 tx-uppercase">Semester</span><p>Genap 2025/2026</p>
            <span class="tx-10 tx-uppercase">Total Produk SKEM</span><p><b>58</b></p>
            <span class="tx-10 tx-uppercase">IP SKEM</span><p><b>2.9</b></p>
            <span class="tx-10 tx-uppercase">Status</span>
            <p class="mg-b-0">Lulus: <b>{lulus}</b> </p>
            <p class="mg-b-0">Ajuan: <b>{ajuan}</b> </p>
            </div></div></div><a href="/skem/mahasiswa/detail?idSkem=X" class="btn">Detail Ajuan</a></div></div>
            <hr><a class="btn" href="#collapse{semester}">Lihat Detail Ajuan</a></div></div></div></div>"##
        )
    }

    #[test]
    fn a_passing_result_is_not_an_approved_application() {
        // The reported bug: "Lulus: Lulus" with "Ajuan: Belum diajukan"
        // showed as Approved.
        let page = format!(
            r#"<div class="row">{}{}{}<div class="col-sm-12 col-lg-4"><div class="card"><div class="card-body"><div class="wd-100p">
            <h5>Semester 7<span></span></h5><div><span class="tx-13">Belum dibuat</span></div>
            <hr><a href="/skem/mahasiswa/tambah?idSmt=1">Buat Ajuan</a></div></div></div></div></div>"#,
            real_card(5, "Lulus", "Lulus", "Telah disetujui"),
            real_card(6, "Belum diajukan", "Lulus", "Belum diajukan"),
            real_card(4, "Lulus", "Belum lulus", "Telah disetujui"),
        );
        let semesters =
            serde_json::to_value(parse_semesters(&Html::parse_document(&page))).unwrap();
        assert_eq!(semesters[0]["semester"], 4);
        assert_eq!(semesters[0]["status"], "incomplete");
        assert_eq!(semesters[1]["status"], "approved");
        assert_eq!(semesters[2]["status"], "not_submitted");
        assert_eq!(semesters[2]["credits"], 58.0);
        assert_eq!(semesters[2]["ip"], 2.9);
        assert_eq!(semesters[3]["status"], "not_started");
    }

    #[test]
    fn conflicting_application_fields_are_unknown() {
        let card = real_card(6, "Lulus", "Lulus", "Telah disetujui").replace(
            "</div></div></div><a",
            r#"<p class="mg-b-0">Ajuan: <b>Belum diajukan</b></p></div></div></div><a"#,
        );
        let semesters =
            serde_json::to_value(parse_semesters(&Html::parse_document(&card))).unwrap();
        assert_eq!(semesters[0]["status"], "unknown");
    }

    #[test]
    fn application_wording_maps_to_its_own_state() {
        assert_eq!(
            application_status("telah disetujui"),
            ApplicationStatus::Approved
        );
        assert_eq!(
            application_status("belum diajukan"),
            ApplicationStatus::NotSubmitted
        );
        assert_eq!(
            application_status("menunggu persetujuan"),
            ApplicationStatus::InReview
        );
        assert_eq!(
            application_status("perlu revisi"),
            ApplicationStatus::Returned
        );
        assert_eq!(application_status("lulus"), ApplicationStatus::Unknown);
    }

    #[test]
    fn the_home_page_links_the_plan() {
        let origin = Url::parse("https://kemahasiswaan.its.ac.id/").unwrap();
        let (_, links) = parse_home(
            r#"<a href="https://kemahasiswaan.its.ac.id/rencana-skem/mbkm/mahasiswa" class="nav-link">
                 <i data-feather="file"></i> <span>Rencana SKEM / Konversi</span></a>
               <a href="https://kemahasiswaan.its.ac.id/skem/mahasiswa" class="nav-link">
                 <span>Ajuan SKEM</span></a>"#,
            &origin,
        );
        assert_eq!(links.plan.unwrap().path(), "/rencana-skem/mbkm/mahasiswa");
        assert_eq!(links.application.unwrap().path(), "/skem/mahasiswa");
    }

    #[test]
    fn the_plan_reports_only_what_the_page_states() {
        let url =
            Url::parse("https://kemahasiswaan.its.ac.id/rencana-skem/mbkm/mahasiswa").unwrap();
        let info = |activities: u32| {
            format!(
                r#"<h5>Informasi Rencana SKEM / Konversi</h5><div class="row">
                <div class="col-12 col-lg-4"><span class="tx-10">Semester saat ini</span><p class="tx-medium">6</p></div>
                <div class="col-12 col-lg-4"><span class="tx-10">Jumlah ajuan rencana kegiatan</span><p class="tx-medium">{activities}</p></div></div>"#
            )
        };
        let submitted = format!(
            r#"<div class="alert alert-success alert-dismissible fade show" role="alert">Rencana SKEM/Konversi telah diajukan</div>{}
            <form action="https://kemahasiswaan.its.ac.id/rencana-skem/mbkm/mahasiswa/batalkan-pengajuan-rencana-skem" method="POST">
            <button type="submit">Batalkan pengajuan</button></form>"#,
            info(5)
        );
        let plan = parse_plan(&submitted, &url).unwrap();
        assert_eq!(plan.status, PlanStatus::Submitted);
        assert_eq!(plan.semester, Some(6));
        assert_eq!(plan.activities, Some(5));

        assert_eq!(
            parse_plan(&info(0), &url).unwrap().status,
            PlanStatus::NotStarted
        );
        // Activities but no stated submission: not claimed either way.
        assert_eq!(
            parse_plan(&info(3), &url).unwrap().status,
            PlanStatus::Unknown
        );
        assert!(parse_plan("<p>Beranda</p>", &url).is_none());
    }

    #[test]
    fn semester_cards_keep_statuses_and_metrics_in_their_own_semester() {
        let document = Html::parse_document(
            r#"
            <div><small>Semester saat ini</small><span>3</span></div>
            <section><div><h3>Semester 1</h3><div>Ajuan ini tidak bisa digunakan.</div></div>
            <div><h3>Semester 2</h3><p>Belum dibuat</p><a>Buat Ajuan</a></div>
            <div><header><h3><span>Semester 3</span></h3><p>Lulus</p></header>
                 <dl><dt>Total Produk SKEM</dt><dd><b>30</b></dd>
                     <dt>IP SKEM</dt><dd><b>2,73</b></dd></dl></div>
            <div><h3>Semester 4</h3><p>Details unavailable</p></div></section>
            "#,
        );
        let semesters = serde_json::to_value(parse_semesters(&document)).unwrap();
        assert_eq!(parse_progress(&document).current_semester, Some(3));
        assert_eq!(semesters[0]["status"], "unavailable");
        assert_eq!(semesters[1]["status"], "not_started");
        assert_eq!(semesters[1]["credits"], serde_json::Value::Null);
        assert_eq!(semesters[2]["status"], "approved");
        assert_eq!(semesters[2]["credits"], 30.0);
        assert_eq!(semesters[2]["ip"], 2.73);
        assert_eq!(semesters[3]["status"], "unknown");
    }

    #[test]
    fn normalize_bounded_bails_early_on_large_containers() {
        let big = "word ".repeat(500);
        let html = format!("<div><p>Semester   3</p><section>{big}</section></div>");
        let document = Html::parse_document(&html);
        let div = document.select(selector("div")).next().unwrap();
        let p = document.select(selector("p")).next().unwrap();
        assert_eq!(normalize_bounded(div, 24), None);
        assert_eq!(normalize_bounded(p, 24).as_deref(), Some("semester 3"));
    }
}
