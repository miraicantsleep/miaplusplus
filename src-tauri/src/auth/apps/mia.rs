use super::{
    AuthResult, Connection, Context, decode_cookie, fresh, read_body_with_limit,
    read_bytes_with_limit,
};
use futures_util::{StreamExt, future::join_all, stream};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

pub(in crate::auth) const SESSION_EXPIRED: &str =
    "The MIA session expired. Reconnect MIA and try again.";
const PAGE_SIZE: usize = 100;
/// How many per-class attendance requests may be in flight at once.
const STATS_CONCURRENCY: usize = 6;
/// Short coalescing window for `/api/presensi/dashboard` shared by concurrent
/// teaching-week and live-class reads.
const PRESENSI_DASHBOARD_TTL: Duration = Duration::from_secs(5);
/// Reuse the semester's Presensi course list when retrying a single class.
const PRESENSI_COURSES_TTL: Duration = Duration::from_secs(10 * 60);

#[derive(Serialize)]
pub struct MiaRecord {
    transcript: AuthResult<Transcript>,
    history: AuthResult<Vec<StudyTerm>>,
}

#[derive(Deserialize, Serialize)]
pub struct StudyTerm {
    #[serde(deserialize_with = "optional_number", default)]
    semester_tempuh: Option<f64>,
    #[serde(deserialize_with = "optional_number", default)]
    ips: Option<f64>,
    #[serde(skip_serializing)]
    semester_id: Option<SemesterId>,
    #[serde(default, skip_serializing)]
    is_created: bool,
    #[serde(skip_serializing)]
    status_mhs: Option<String>,
}

impl StudyTerm {
    fn detail_for_previous(&self, previous: &Self) -> Option<&SemesterId> {
        let (previous_number, number) = previous.semester_tempuh.zip(self.semester_tempuh)?;
        if number - previous_number == 1.0
            && !previous.ips.is_some_and(|ips| ips <= 4.0)
            && previous.status_mhs.as_deref() != Some("C")
            && self.is_created
            && self.status_mhs.as_deref() != Some("C")
        {
            self.semester_id.as_ref()
        } else {
            None
        }
    }
}

/// MIA's transcript rows (the counted grade of each course). Only the fields needed for
/// a semester's IPS are read; identity fields are ignored.
#[derive(Deserialize)]
struct GradeList {
    #[serde(default)]
    transkrip: Vec<GradeRow>,
}

#[derive(Deserialize)]
struct GradeRow {
    id_smt: Option<SemesterId>,
    #[serde(deserialize_with = "optional_number", default)]
    sks: Option<f64>,
    #[serde(deserialize_with = "optional_number", default)]
    sxn: Option<f64>,
    /// Empty until the course is graded, e.g. in the current semester.
    nilai_huruf: Option<String>,
}

impl GradeList {
    /// The IPS of each semester, total grade points / total SKS, numbered in order.
    /// MIA's grades page also splits a semester by study stage; here a first-year course
    /// taken again counts in its own semester, as on the app's transcript page
    /// (`bySemester` in transcript.ts), or every later semester would be numbered one up.
    fn semesters(&self) -> Vec<StudyTerm> {
        let mut groups: Vec<(String, f64, f64)> = Vec::new();
        for row in &self.transkrip {
            let (Some(semester), Some(sks)) = (&row.id_smt, row.sks) else {
                continue;
            };
            let graded = row
                .nilai_huruf
                .as_deref()
                .is_some_and(|l| !l.trim().is_empty());
            if sks <= 0.0 || !graded {
                continue;
            }
            let key = semester.query_value();
            let sxn = row.sxn.unwrap_or_default();
            match groups.iter_mut().find(|(k, _, _)| *k == key) {
                Some((_, total_sks, total_sxn)) => {
                    *total_sks += sks;
                    *total_sxn += sxn;
                }
                None => groups.push((key, sks, sxn)),
            }
        }
        groups.sort_by(|a, b| a.0.cmp(&b.0));
        groups
            .into_iter()
            .enumerate()
            .map(|(index, (_, sks, sxn))| StudyTerm {
                semester_tempuh: Some((index + 1) as f64),
                ips: Some((sxn / sks * 100.0).round() / 100.0).filter(|ips| *ips <= 4.0),
                semester_id: None,
                is_created: false,
                status_mhs: None,
            })
            .collect()
    }
}

#[derive(Deserialize)]
struct StudyPlanDetail {
    #[serde(deserialize_with = "optional_number", default)]
    ips_lalu: Option<f64>,
}

#[derive(Deserialize, Serialize)]
pub struct MiaCourse {
    #[serde(deserialize_with = "trimmed")]
    nama_mk: String,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    nama_mk_en: Option<String>,
    kode_mk: String,
    kelas: String,
    jadwal_berulang: Vec<MiaSlot>,
    jadwal_khusus: Vec<MiaSlot>,
    /// The class's lecturers, in MIA's order.
    #[serde(default)]
    pengajar: Vec<Lecturer>,
    /// Credit load of the class, counted toward this semester's SKS.
    #[serde(deserialize_with = "optional_number", default)]
    sks: Option<f64>,
}

#[derive(Deserialize, Serialize)]
struct Lecturer {
    nama: Option<String>,
    gelar_depan: Option<String>,
    gelar_belakang: Option<String>,
}

/// One meeting of a class from Presensi. Only these fields are read;
/// MIA's location, device and IP details for the check-in are never kept.
#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Meeting {
    #[serde(deserialize_with = "optional_number", default)]
    pertemuan_ke: Option<f64>,
    tanggal: Option<String>,
    jam_mulai: Option<String>,
    jam_selesai: Option<String>,
    /// H present, I excused, S sick, A absent; null when not yet recorded.
    jenis_hadir: Option<String>,
    topik_kuliah: Option<String>,
    topik_kuliah_en: Option<String>,
    ruangan: Option<String>,
    dosen: Option<String>,
}

/// The student's transcript: the counted grade for every course passed or
/// taken, with IP per study stage. Identity fields are not kept.
#[derive(Deserialize, Serialize)]
pub struct Transcript {
    #[serde(deserialize_with = "optional_number", default)]
    ipk: Option<f64>,
    #[serde(deserialize_with = "optional_number", default)]
    sks_lulus: Option<f64>,
    #[serde(deserialize_with = "optional_number", default)]
    sks_tempuh: Option<f64>,
    #[serde(default)]
    tahap_kuliah: Option<Vec<Stage>>,
    #[serde(default)]
    transkrip: Vec<TranscriptCourse>,
}

impl Transcript {
    /// MIA lists no graded course and no passed SKS.
    fn has_no_grades(&self) -> bool {
        self.sks_lulus.is_none_or(|sks| sks <= 0.0)
            && !self.transkrip.iter().any(|course| {
                course
                    .nilai_huruf
                    .as_deref()
                    .is_some_and(|grade| !grade.trim().is_empty())
            })
    }
}

#[derive(Deserialize, Serialize)]
struct Stage {
    #[serde(deserialize_with = "optional_number", default)]
    id_tahap_kuliah: Option<f64>,
    nama: Option<String>,
    #[serde(deserialize_with = "optional_number", default)]
    ip: Option<f64>,
    #[serde(deserialize_with = "optional_number", default)]
    total_sks: Option<f64>,
}

#[derive(Deserialize, Serialize)]
struct TranscriptCourse {
    kode_mk: Option<String>,
    nama: Option<String>,
    nama_en: Option<String>,
    #[serde(deserialize_with = "optional_number", default)]
    sks: Option<f64>,
    nilai_huruf: Option<String>,
    #[serde(deserialize_with = "optional_number", default)]
    nilai_angka: Option<f64>,
    semester: Option<String>,
    id_smt: Option<SemesterId>,
    #[serde(deserialize_with = "optional_number", default)]
    id_tahap_kuliah: Option<f64>,
}

#[derive(Deserialize, Serialize)]
struct MiaSlot {
    nama_hari_en: Option<String>,
    nama_hari: Option<String>,
    tanggal: Option<String>,
    jam_mulai: Option<String>,
    jam_selesai: Option<String>,
    kode_ruang: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keterangan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    jenis: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    topik: Option<String>,
}

#[derive(Deserialize)]
struct Semester {
    id: SemesterId,
    is_aktif: bool,
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
enum SemesterId {
    Number(u64),
    Text(String),
}

impl SemesterId {
    fn query_value(&self) -> String {
        match self {
            Self::Number(value) => value.to_string(),
            Self::Text(value) => value.clone(),
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct AcademicProgress {
    #[serde(deserialize_with = "optional_number", default)]
    ipk: Option<f64>,
    #[serde(deserialize_with = "optional_number", default)]
    sks_lulus: Option<f64>,
    #[serde(deserialize_with = "optional_number", default)]
    sks_tempuh: Option<f64>,
}

/// MIA names sometimes end in a space ("Fisika Dasar "); the same course
/// must read the same everywhere.
fn trimmed<'de, D: serde::Deserializer<'de>>(input: D) -> Result<String, D::Error> {
    let text = String::deserialize(input)?;
    Ok(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn optional_number<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<f64>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Number {
        Number(f64),
        Text(String),
    }
    Ok(Option::<Number>::deserialize(input)?
        .and_then(|value| match value {
            Number::Number(number) => Some(number),
            Number::Text(text) => text.parse().ok(),
        })
        .filter(|number| number.is_finite() && *number >= 0.0))
}

/// A class id that is safe to place in a MIA path segment.
fn valid_class_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

#[derive(Deserialize)]
struct ApiResponse<T> {
    data: T,
}

/// The class Presensi's dashboard highlights: the one in progress or next today.
#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct LiveClass {
    id_tm_kuliah: Option<SemesterId>,
    id_kelas: Option<SemesterId>,
    nama_mk: Option<String>,
    nama_mk_en: Option<String>,
    kelas: Option<String>,
    kode_mk: Option<String>,
    /// "L" offline, "D" online, anything else hybrid.
    jenis_tm: Option<String>,
    /// akan_datang, belum_dimulai, sedang_berlangsung, selesai or terlewat.
    status: Option<String>,
    /// The student's recorded attendance; null until they check in.
    #[serde(default)]
    hadir_mhs: Value,
    #[serde(default)]
    tm_mulai: Value,
    #[serde(deserialize_with = "optional_number", default, skip_serializing)]
    pertemuan_ke: Option<f64>,
}

/// MIA's status for a meeting that is running now.
const IN_PROGRESS: &str = "sedang_berlangsung";

/// Whether MIA's attendance value actually represents a recorded status
/// (not null, false, empty string, or empty array/object).
fn has_recorded_attendance(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => false,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        Value::Bool(true) | Value::Number(_) => true,
    }
}

fn value_id(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        Value::Number(num) => Some(num.to_string()),
        _ => None,
    }
}

fn meeting_id_of(item: &Value) -> Option<String> {
    ["id_tm_kuliah", "id_tm", "id"]
        .into_iter()
        .find_map(|field| item.get(field).and_then(value_id))
}

fn attendance_of(item: &Value) -> Option<Value> {
    ["jenis_hadir", "hadir_mhs", "status_hadir"]
        .into_iter()
        .find_map(|field| {
            item.get(field)
                .filter(|v| has_recorded_attendance(v))
                .cloned()
        })
}

fn meeting_date_of(live: &LiveClass) -> Option<&str> {
    let raw = live.tm_mulai.as_str()?.trim();
    (raw.len() >= 10
        && raw.as_bytes()[4] == b'-'
        && raw.as_bytes()[7] == b'-'
        && raw[..10]
            .bytes()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit()))
    .then(|| &raw[..10])
}

/// Finds the student's recorded attendance for `live` from `/api/presensi/{id_kelas}/tm`,
/// which carries the authoritative `jenis_hadir` even when `/api/presensi/dashboard`'s
/// widget leaves `hadir_mhs` null.
fn recorded_attendance_in_meetings(live: &LiveClass, meetings: &[Value]) -> Option<Value> {
    if let Some(target_id) = live.meeting_id()
        && let Some(found) = meetings
            .iter()
            .find(|item| meeting_id_of(item).as_deref() == Some(target_id.as_str()))
    {
        return attendance_of(found);
    }
    if let Some(target_no) = live.pertemuan_ke
        && let Some(found) = meetings.iter().find(|item| {
            item.get("pertemuan_ke")
                .and_then(|v| {
                    v.as_f64()
                        .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
                })
                .is_some_and(|no| (no - target_no).abs() < f64::EPSILON)
        })
    {
        return attendance_of(found);
    }
    if let Some(found) = meetings
        .iter()
        .find(|item| item.get("status").and_then(Value::as_str) == Some(IN_PROGRESS))
    {
        return attendance_of(found);
    }
    if let Some(date) = meeting_date_of(live) {
        let same_day: Vec<&Value> = meetings
            .iter()
            .filter(|item| {
                item.get("tanggal")
                    .and_then(Value::as_str)
                    .is_some_and(|t| t.starts_with(date))
            })
            .collect();
        if same_day.len() == 1 {
            return attendance_of(same_day[0]);
        }
    }
    None
}

impl LiveClass {
    fn meeting_id(&self) -> Option<String> {
        self.id_tm_kuliah.as_ref().map(SemesterId::query_value)
    }
    fn class_id(&self) -> Option<String> {
        self.id_kelas
            .as_ref()
            .map(SemesterId::query_value)
            .filter(|id| valid_class_id(id))
    }
    fn is_checked_in(&self) -> bool {
        self.status.as_deref() == Some(IN_PROGRESS) && has_recorded_attendance(&self.hadir_mhs)
    }
    /// MIA offers check-in only while the meeting runs and nothing is recorded.
    fn open_for_check_in(&self) -> bool {
        self.status.as_deref() == Some(IN_PROGRESS) && !has_recorded_attendance(&self.hadir_mhs)
    }
}

#[derive(Deserialize)]
struct LiveDashboard {
    #[serde(default)]
    widget: Value,
}

/// Reads the widget, which MIA leaves empty (null, [] or {}) without a class.
fn live_class(dashboard: LiveDashboard) -> Option<LiveClass> {
    serde_json::from_value::<LiveClass>(dashboard.widget)
        .ok()
        .filter(|live| live.meeting_id().is_some_and(|id| valid_class_id(&id)))
}

/// The body MIA's own check-in form sends, after the same checks it makes.
fn check_in_body(
    meeting_id: &str,
    mode: &str,
    code: &str,
    latitude: f64,
    longitude: f64,
) -> AuthResult<Value> {
    if !valid_class_id(meeting_id) {
        return Err("You can't check in to this meeting.".into());
    }
    if !matches!(mode, "L" | "D") {
        return Err("Choose offline or online attendance.".into());
    }
    if code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("The attendance code is 6 digits.".into());
    }
    if !(latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude))
    {
        return Err("Your location could not be read.".into());
    }
    Ok(serde_json::json!({
        "jenis_hadir_tm": mode,
        "kode": code,
        "latitude": latitude,
        "longitude": longitude,
    }))
}

/// Translates MIA's raw snake_case Presensi error codes into clear messages.
fn friendly_mia_error(raw: &str) -> String {
    let trimmed = raw.trim();
    let key = trimmed.to_ascii_lowercase();
    let mapped = match key.as_str() {
        "invalid_kode_akses"
        | "kode_akses_tidak_valid"
        | "kode_akses_salah"
        | "invalid_kode"
        | "invalid_code" => Some("Wrong attendance code. Check the 6-digit code and try again."),
        "kode_akses_expired"
        | "kode_akses_kadaluarsa"
        | "kode_akses_kedaluwarsa"
        | "expired_kode_akses"
        | "kode_expired" => {
            Some("This attendance code has expired. Ask your lecturer for a new one.")
        }
        "kehadiran_mahasiswa_sudah_ditandai"
        | "sudah_presensi"
        | "mahasiswa_sudah_presensi"
        | "kehadiran_sudah_dicatat"
        | "already_checked_in" => Some("You've already checked in to this class."),
        "pertemuan_belum_dimulai"
        | "tatap_muka_belum_dimulai"
        | "tm_belum_dimulai"
        | "presensi_belum_dibuka" => Some("Check-in hasn't opened yet for this class."),
        "pertemuan_sudah_selesai"
        | "tatap_muka_sudah_selesai"
        | "tm_sudah_selesai"
        | "presensi_sudah_ditutup"
        | "presensi_ditutup"
        | "pertemuan_ditutup" => Some("Check-in for this class is closed."),
        "lokasi_diluar_jangkauan"
        | "diluar_jangkauan"
        | "diluar_radius"
        | "lokasi_diluar_radius"
        | "outside_radius"
        | "invalid_location"
        | "lokasi_tidak_valid" => Some(
            "Your location is outside this class's area. Wait until it's found again, then try once more.",
        ),
        "mahasiswa_tidak_terdaftar" | "tidak_terdaftar" | "mahasiswa_bukan_peserta" => {
            Some("You're not listed as a student in this class.")
        }
        "jenis_hadir_tidak_valid" | "invalid_jenis_hadir" | "mode_tidak_valid" => {
            Some("That attendance mode isn't allowed for this meeting.")
        }
        "terlalu_banyak_percobaan" | "too_many_attempts" => {
            Some("Too many attempts. Wait a moment and try again.")
        }
        _ => None,
    };
    if let Some(message) = mapped {
        return message.to_owned();
    }
    // Never show raw snake_case keys like `some_unknown_error` to the user.
    if trimmed.contains('_')
        && !trimmed.contains(' ')
        && trimmed
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        let words = trimmed.replace('_', " ");
        let mut chars = words.chars();
        if let Some(first) = chars.next() {
            return format!("{}{}.", first.to_uppercase(), chars.as_str());
        }
    }
    trimmed.chars().take(300).collect()
}

/// MIA's own reason for refusing a request, kept short and human-readable.
fn mia_message(body: &str) -> Option<String> {
    let json = serde_json::from_str::<Value>(body).ok()?;
    let raw = ["message", "error", "code"]
        .into_iter()
        .find_map(|field| json.get(field)?.as_str())?
        .trim();
    (!raw.is_empty()).then(|| friendly_mia_error(raw))
}

#[derive(Deserialize)]
struct AttendanceDashboard {
    kuliah: Option<Vec<AttendanceCourse>>,
}

#[derive(Deserialize)]
struct PresensiWeek {
    #[serde(deserialize_with = "optional_number", default)]
    minggu_ke: Option<f64>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct AttendanceCourse {
    id_kelas: SemesterId,
    #[serde(deserialize_with = "trimmed")]
    nama_mk: String,
    nama_kelas: Option<String>,
    is_wajib_presensi: Option<bool>,
}

#[derive(Deserialize, Serialize)]
pub struct AttendanceStats {
    hadir: Option<u32>,
    izin: Option<u32>,
    sakit: Option<u32>,
    alpa: Option<u32>,
}

#[derive(Serialize)]
pub struct Attendance {
    courses: Vec<AttendanceCourse>,
    stats: Option<AttendanceStats>,
    /// Totals for every class, present only when all were requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    all: Option<Vec<ClassStats>>,
}

#[derive(Serialize)]
pub struct ClassStats {
    id_kelas: String,
    stats: Result<AttendanceStats, String>,
    /// Meetings MIA has opened so far, recorded or not, oldest first.
    meetings: Result<Vec<Meeting>, String>,
    /// Meetings planned for the semester, from the lecturers' plan.
    planned: Option<u32>,
}

#[derive(Deserialize)]
struct ClassDetail {
    #[serde(default)]
    dosen_pengajar_rencana: Vec<LecturerPlan>,
}

#[derive(Deserialize)]
struct LecturerPlan {
    #[serde(deserialize_with = "optional_number", default)]
    rencana_tm: Option<f64>,
}

impl ClassDetail {
    /// Team-taught classes split the meetings between lecturers, so the plan
    /// is their sum; an implausible sum falls back to the largest share.
    fn planned(&self) -> Option<u32> {
        let shares: Vec<f64> = self
            .dosen_pengajar_rencana
            .iter()
            .filter_map(|plan| plan.rencana_tm)
            .filter(|n| *n > 0.0)
            .collect();
        let sum: f64 = shares.iter().sum();
        let total = if sum <= 32.0 {
            sum
        } else {
            shares.iter().copied().fold(0.0, f64::max)
        };
        (total >= 1.0).then_some(total as u32)
    }
}

impl Connection {
    async fn mia_data<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
        context: &Context,
    ) -> AuthResult<T> {
        let mut request = self
            .client
            .get(self.url(path))
            .query(query)
            .header("Accept", "application/json")
            .header("Referer", self.origin.as_str());
        if let Some(csrf) = self.cookie("CSRF-TOKEN") {
            request = request.header("X-CSRF-TOKEN", decode_cookie(&csrf)?);
        }
        let response = self.request(request, context).await?;
        if response.status().is_redirection() || response.status().as_u16() == 401 {
            return Err(SESSION_EXPIRED.into());
        }
        if !response.status().is_success() {
            return Err("MIA could not load your data. Check access in MIA and try again.".into());
        }
        serde_json::from_slice::<ApiResponse<T>>(
            &read_bytes_with_limit(response, context, 1024 * 1024).await?,
        )
        .map(|response| response.data)
        .map_err(|_| "MIA returned an unexpected response.".into())
    }

    /// Reads `/api/presensi/dashboard` with singleflight coalescing and a short
    /// TTL so concurrent teaching-week and live-class calls share one request.
    /// Check-in passes `fresh_only = true` to always read live state.
    async fn presensi_dashboard(&self, fresh_only: bool, context: &Context) -> AuthResult<Value> {
        if !fresh_only
            && let Some((at, value)) = &self.memo.lock().unwrap().presensi_dashboard
            && fresh(*at, Instant::now(), PRESENSI_DASHBOARD_TTL)
        {
            return Ok(value.clone());
        }
        let _guard = context.race(self.inflight_dashboard.lock()).await?;
        if !fresh_only
            && let Some((at, value)) = &self.memo.lock().unwrap().presensi_dashboard
            && fresh(*at, Instant::now(), PRESENSI_DASHBOARD_TTL)
        {
            return Ok(value.clone());
        }
        let value: Value = self
            .mia_data("/api/presensi/dashboard", &[], context)
            .await?;
        self.memo.lock().unwrap().presensi_dashboard = Some((Instant::now(), value.clone()));
        Ok(value)
    }

    /// MIA's active semester id, read once per connection.
    pub(super) async fn active_semester(&self, context: &Context) -> AuthResult<String> {
        self.semester
            .get_or_try_init(|| async {
                let semesters = self
                    .mia_data::<Vec<Semester>>("/api/periode-akademik/semester", &[], context)
                    .await?;
                let semester = semesters
                    .into_iter()
                    .find(|term| term.is_aktif)
                    .ok_or("MIA did not identify an active semester.")?;
                Ok(semester.id.query_value())
            })
            .await
            .cloned()
    }

    pub(in crate::auth) async fn mia_attendance(
        &self,
        class_id: Option<&str>,
        all_stats: bool,
        context: &Context,
    ) -> AuthResult<Attendance> {
        let semester = self.active_semester(context).await?;
        let cached_courses = (class_id.is_some() && !all_stats)
            .then(|| {
                let memo = self.memo.lock().unwrap();
                memo.presensi_courses
                    .as_ref()
                    .filter(|(at, sem, _)| {
                        *sem == semester && fresh(*at, Instant::now(), PRESENSI_COURSES_TTL)
                    })
                    .map(|(_, _, list)| list.clone())
            })
            .flatten();
        let courses = match cached_courses {
            Some(courses) => courses,
            None => {
                let courses = self
                    .mia_data::<AttendanceDashboard>(
                        "/api/presensi/dashboard",
                        &[("id_smt", &semester)],
                        context,
                    )
                    .await?
                    .kuliah
                    .unwrap_or_default();
                self.memo.lock().unwrap().presensi_courses =
                    Some((Instant::now(), semester.clone(), courses.clone()));
                courses
            }
        };
        let stats = if let Some(id) = class_id {
            if !valid_class_id(id)
                || !courses
                    .iter()
                    .any(|course| course.id_kelas.query_value() == id)
            {
                return Err("This class is not on your current Presensi list.".into());
            }
            Some(
                self.mia_data(&format!("/api/presensi/{id}/stats"), &[], context)
                    .await?,
            )
        } else {
            None
        };
        let all = if all_stats {
            let mut seen = HashSet::new();
            let ids: Vec<_> = courses
                .iter()
                .map(|course| course.id_kelas.query_value())
                .filter(|id| valid_class_id(id) && seen.insert(id.clone()))
                .collect();
            let mut ordered: Vec<(usize, ClassStats)> = stream::iter(ids.into_iter().enumerate())
                .map(|(index, id)| async move {
                    let stats_path = format!("/api/presensi/{id}/stats");
                    let detail_path = format!("/api/presensi/{id}");
                    let (stats, meetings, detail) = tokio::join!(
                        self.mia_data(&stats_path, &[], context),
                        self.mia_meetings(&id, context),
                        self.mia_data::<ClassDetail>(&detail_path, &[], context),
                    );
                    (
                        index,
                        ClassStats {
                            id_kelas: id,
                            stats,
                            meetings,
                            planned: detail.ok().and_then(|detail| detail.planned()),
                        },
                    )
                })
                .buffer_unordered(STATS_CONCURRENCY)
                .collect::<Vec<_>>()
                .await;
            ordered.sort_by_key(|(index, _)| *index);
            let all: Vec<ClassStats> = ordered.into_iter().map(|(_, item)| item).collect();
            if all.iter().any(|item| {
                item.stats.as_ref().is_err_and(|e| e == SESSION_EXPIRED)
                    || item.meetings.as_ref().is_err_and(|e| e == SESSION_EXPIRED)
            }) {
                return Err(SESSION_EXPIRED.into());
            }
            Some(all)
        } else {
            None
        };
        Ok(Attendance {
            courses,
            stats,
            all,
        })
    }

    /// A class's meetings as the student sees them in Presensi.
    async fn mia_meetings(&self, id: &str, context: &Context) -> AuthResult<Vec<Meeting>> {
        let mut meetings: Vec<Meeting> = self
            .mia_data(
                &format!("/api/presensi/{id}/tm"),
                &[("id_role", "mhs")],
                context,
            )
            .await?;
        meetings.sort_by(|a, b| {
            a.pertemuan_ke
                .unwrap_or(f64::MAX)
                .total_cmp(&b.pertemuan_ke.unwrap_or(f64::MAX))
        });
        Ok(meetings)
    }

    pub(in crate::auth) async fn mia_record(&self, context: &Context) -> AuthResult<MiaRecord> {
        let response = self
            .mia_data::<Value>("/api/penilaian/transkrip/transkrip-matkul", &[], context)
            .await;
        let (transcript, terms) = match response {
            Ok(data) => transcript_and_terms(data),
            Err(error) if error == SESSION_EXPIRED => return Err(error),
            Err(error) => (Err(error), Vec::new()),
        };
        let history = if !terms.is_empty() {
            Ok(terms)
        } else if transcript.as_ref().is_ok_and(Transcript::has_no_grades) {
            // Nothing graded yet, e.g. a first semester. The study plan would
            // report this term's IPS as 0 before any grade exists.
            Ok(Vec::new())
        } else {
            context.check()?;
            self.mia_plan_history(context).await
        };
        if history
            .as_ref()
            .is_err_and(|error| error == SESSION_EXPIRED)
        {
            return Err(SESSION_EXPIRED.into());
        }
        Ok(MiaRecord {
            transcript,
            history,
        })
    }

    pub(in crate::auth) async fn mia_schedule(
        &self,
        context: &Context,
    ) -> AuthResult<Vec<MiaCourse>> {
        let semester = self.active_semester(context).await?;
        let (local, english) = tokio::join!(
            self.mia_schedule_language(&semester, "id", context),
            self.mia_schedule_language(&semester, "en", context)
        );
        let mut courses = local?;
        if let Ok(english) = english {
            let mut names: HashMap<_, _> = english
                .into_iter()
                .filter(|course| !course.nama_mk.is_empty())
                .map(|course| ((course.kode_mk, course.kelas), course.nama_mk))
                .collect();
            for course in &mut courses {
                if let Some(name) = names.remove(&(course.kode_mk.clone(), course.kelas.clone())) {
                    course.nama_mk_en = Some(name);
                }
            }
        }
        Ok(courses)
    }

    async fn mia_schedule_language(
        &self,
        semester: &str,
        language: &str,
        context: &Context,
    ) -> AuthResult<Vec<MiaCourse>> {
        let mut courses = Vec::new();
        let mut seen = HashSet::new();
        for offset in (0..500).step_by(PAGE_SIZE) {
            let page = self
                .mia_data::<Vec<MiaCourse>>(
                    "/api/jadwal-perkuliahan/jadwal-kuliah",
                    &[
                        ("smt_id", semester),
                        ("mhs_id", "me"),
                        ("offset", &offset.to_string()),
                        ("limit", &PAGE_SIZE.to_string()),
                        ("language", language),
                    ],
                    context,
                )
                .await?;
            let complete = page.len() < PAGE_SIZE;
            for course in page {
                if !seen.insert((course.kode_mk.clone(), course.kelas.clone())) {
                    return Err("MIA repeated a page of your timetable. Please try again.".into());
                }
                courses.push(course);
            }
            if complete {
                return Ok(courses);
            }
        }
        Err("MIA returned too many courses. Open MIA to see your full timetable.".into())
    }

    /// The older source: study plans, with IPS backfilled from the next
    /// term's plan detail for the last few semesters only.
    async fn mia_plan_history(&self, context: &Context) -> AuthResult<Vec<StudyTerm>> {
        let mut terms = self
            .mia_data::<Vec<StudyTerm>>("/api/frs/rencana-studi", &[], context)
            .await?;
        terms.retain(|term| term.semester_tempuh.is_some());
        terms.sort_by(|a, b| {
            a.semester_tempuh
                .unwrap_or_default()
                .total_cmp(&b.semester_tempuh.unwrap_or_default())
        });

        // The detail for term N+1 reports the IPS for term N. Fetch them
        // concurrently instead of serially.
        let mut detail_targets: Vec<(usize, String)> = Vec::new();
        for index in (1..terms.len()).rev() {
            if detail_targets.len() == 3 {
                break;
            }
            let Some(id) = terms[index].detail_for_previous(&terms[index - 1]) else {
                continue;
            };
            detail_targets.push((index - 1, id.query_value()));
        }
        let details = join_all(
            detail_targets
                .iter()
                .map(|(target_idx, smt_id)| async move {
                    let detail = self
                        .mia_data::<StudyPlanDetail>(
                            "/api/frs/mahasiswa/me/rencana-studi/detail",
                            &[("smt_id", smt_id.as_str())],
                            context,
                        )
                        .await;
                    (*target_idx, detail)
                }),
        )
        .await;
        for (target_idx, detail) in details {
            match detail {
                Ok(detail) => terms[target_idx].ips = detail.ips_lalu.filter(|ips| *ips <= 4.0),
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) => {}
            }
        }
        terms.retain(|term| term.status_mhs.as_deref() != Some("C"));
        Ok(terms)
    }

    pub(in crate::auth) async fn mia_progress(
        &self,
        context: &Context,
    ) -> AuthResult<Option<AcademicProgress>> {
        self.mia_data("/api/frs/mahasiswa/me/informasi-terbaru", &[], context)
            .await
    }

    pub(in crate::auth) async fn mia_live_class(
        &self,
        context: &Context,
    ) -> AuthResult<Option<LiveClass>> {
        self.mia_live_class_with(false, context).await
    }

    async fn mia_live_class_with(
        &self,
        fresh_only: bool,
        context: &Context,
    ) -> AuthResult<Option<LiveClass>> {
        let value = self.presensi_dashboard(fresh_only, context).await?;
        let dashboard: LiveDashboard =
            serde_json::from_value(value).map_err(|_| "MIA returned an unexpected response.")?;
        let Some(mut live) = live_class(dashboard) else {
            return Ok(None);
        };
        // Cross-check the class's meeting list (`/tm?id_role=mhs`) because the
        // dashboard widget can leave `hadir_mhs` null even after check-in.
        if live.open_for_check_in()
            && let Some(class_id) = live.class_id()
        {
            match self
                .mia_data::<Vec<Value>>(
                    &format!("/api/presensi/{class_id}/tm"),
                    &[("id_role", "mhs")],
                    context,
                )
                .await
            {
                Ok(meetings) => {
                    if let Some(recorded) = recorded_attendance_in_meetings(&live, &meetings) {
                        live.hadir_mhs = recorded;
                    }
                }
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) => {}
            }
        }
        Ok(Some(live))
    }

    /// Records the student as present, as MIA's Hadir form does.
    pub(in crate::auth) async fn mia_check_in(
        &self,
        meeting_id: &str,
        mode: &str,
        code: &str,
        latitude: f64,
        longitude: f64,
        context: &Context,
    ) -> AuthResult<()> {
        let body = check_in_body(meeting_id, mode, code, latitude, longitude)?;
        // Only the meeting MIA has open for this student right now (never cached).
        let live = self.mia_live_class_with(true, context).await?;
        if live.as_ref().is_some_and(|live| {
            live.is_checked_in() && live.meeting_id().as_deref() == Some(meeting_id)
        }) {
            return Err("You've already checked in to this class.".into());
        }
        if !live.as_ref().is_some_and(|live| {
            live.open_for_check_in() && live.meeting_id().as_deref() == Some(meeting_id)
        }) {
            return Err("Check-in for this class is no longer open in MIA.".into());
        }
        let mut request = self
            .client
            .put(self.url(&format!("/api/presensi/tm/{meeting_id}/mahasiswa/self")))
            .header("Accept", "application/json")
            .header("Referer", self.origin.as_str())
            .header("Origin", self.origin.origin().ascii_serialization())
            .json(&body);
        if let Some(csrf) = self.cookie("CSRF-TOKEN") {
            request = request.header("X-CSRF-TOKEN", decode_cookie(&csrf)?);
        }
        let response = self.request(request, context).await?;
        let status = response.status();
        if status.is_redirection() || matches!(status.as_u16(), 401 | 419) {
            return Err(SESSION_EXPIRED.into());
        }
        if status.is_success() {
            self.memo.lock().unwrap().presensi_dashboard = None;
            return Ok(());
        }
        let body = read_body_with_limit(response, context, 64 * 1024)
            .await
            .unwrap_or_default();
        let message =
            mia_message(&body).unwrap_or_else(|| "MIA did not accept the check-in.".into());
        if message == "You've already checked in to this class." {
            self.memo.lock().unwrap().presensi_dashboard = None;
        }
        Err(message)
    }

    pub(in crate::auth) async fn mia_teaching_week(
        &self,
        context: &Context,
    ) -> AuthResult<Option<f64>> {
        let value = self.presensi_dashboard(false, context).await?;
        let week: PresensiWeek =
            serde_json::from_value(value).map_err(|_| "MIA returned an unexpected response.")?;
        Ok(week.minggu_ke)
    }
}

/// The counted IPS rows can still be useful when other transcript fields are invalid.
fn transcript_and_terms(data: Value) -> (AuthResult<Transcript>, Vec<StudyTerm>) {
    let terms = GradeList::deserialize(&data)
        .map(|grades| grades.semesters())
        .unwrap_or_default();
    let transcript = serde_json::from_value::<Transcript>(data)
        .map(|mut transcript| {
            transcript
                .transkrip
                .retain(|course| course.sks.is_some_and(|sks| sks > 0.0));
            transcript
        })
        .map_err(|_| "MIA returned an unexpected transcript.".into());
    (transcript, terms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_semester_has_one_ips_whatever_its_courses_belong_to() {
        let list: GradeList = serde_json::from_value(serde_json::json!({
            "nama": "Student", "nrp": "5025", "tgl_lahir": "2004-01-01",
            "transkrip": [
                {"id_smt": "20232", "id_tahap_kuliah": 2, "sks": 3, "sxn": 7.5, "nilai_huruf": "BC"},
                {"id_smt": "20231", "id_tahap_kuliah": 2, "sks": 4, "sxn": 16, "nilai_huruf": "A"},
                {"id_smt": "20231", "id_tahap_kuliah": 2, "sks": 2, "sxn": 4, "nilai_huruf": "C"},
                {"id_smt": "20232", "id_tahap_kuliah": 2, "sks": 4, "sxn": 16, "nilai_huruf": "A"},
                {"id_smt": 20241, "id_tahap_kuliah": 2, "sks": "3", "sxn": "9", "nilai_huruf": "B"},
                {"id_smt": "20241", "id_tahap_kuliah": 1, "sks": 3, "sxn": 12, "nilai_huruf": "A"},
                {"id_smt": "20241", "id_tahap_kuliah": 2, "sks": 0, "sxn": 0, "nilai_huruf": "A"},
                {"id_smt": "20251", "id_tahap_kuliah": 2, "sks": 3, "sxn": 0, "nilai_huruf": null},
                {"id_smt": "20251", "id_tahap_kuliah": 2, "sks": 3, "sxn": 0, "nilai_huruf": " "},
                {"sks": 3, "sxn": 12, "nilai_huruf": "A"}
            ]
        }))
        .unwrap();
        let terms = list.semesters();
        let out: Vec<(f64, f64)> = terms
            .iter()
            .map(|t| (t.semester_tempuh.unwrap(), t.ips.unwrap()))
            .collect();
        // 20231: 20/6 = 3.33; 20232: 23.5/7 = 3.36; 20241: 21/6 = 3.5, with a
        // first-year course taken again.
        assert_eq!(out, vec![(1.0, 3.33), (2.0, 3.36), (3.0, 3.5)]);
    }

    #[test]
    fn a_first_semester_transcript_has_no_grades() {
        let transcript = |value: Value| serde_json::from_value::<Transcript>(value).unwrap();
        assert!(
            transcript(serde_json::json!({
                "ipk": 0, "sks_lulus": 0, "sks_tempuh": 0, "transkrip": [], "tahap_kuliah": []
            }))
            .has_no_grades()
        );
        assert!(
            transcript(serde_json::json!({
                "sks_lulus": 0,
                "transkrip": [{"sks": 3, "nilai_huruf": null}, {"sks": 2, "nilai_huruf": " "}]
            }))
            .has_no_grades()
        );
        assert!(
            !transcript(serde_json::json!({
                "sks_lulus": 0, "transkrip": [{"sks": 3, "nilai_huruf": "AB"}]
            }))
            .has_no_grades()
        );
        assert!(!transcript(serde_json::json!({"sks_lulus": 18, "transkrip": []})).has_no_grades());
    }

    #[test]
    fn live_class_reads_the_widget_or_nothing() {
        let dashboard = |widget: Value| LiveDashboard { widget };
        let live = live_class(dashboard(serde_json::json!({
            "id_tm_kuliah": 9123, "id_kelas": "77", "nama_mk": "Jaringan Komputer",
            "kelas": "A", "kode_mk": "EF234302", "jenis_tm": "H",
            "status": "sedang_berlangsung", "hadir_mhs": null, "tm_mulai": "07:31",
            "extra": [1, 2]
        })))
        .unwrap();
        assert_eq!(live.meeting_id().as_deref(), Some("9123"));
        assert!(live.open_for_check_in());
        let present = live_class(dashboard(serde_json::json!({
            "id_tm_kuliah": "9123", "status": "sedang_berlangsung", "hadir_mhs": "H"
        })))
        .unwrap();
        assert!(!present.open_for_check_in());
        assert!(present.is_checked_in());
        let empty_string = live_class(dashboard(serde_json::json!({
            "id_tm_kuliah": "9123", "status": "sedang_berlangsung", "hadir_mhs": ""
        })))
        .unwrap();
        assert!(empty_string.open_for_check_in());
        assert!(!empty_string.is_checked_in());
        for empty in [Value::Null, serde_json::json!([]), serde_json::json!({})] {
            assert_eq!(live_class(dashboard(empty)), None);
        }
        assert_eq!(
            live_class(dashboard(serde_json::json!({"id_tm_kuliah": "../x"}))),
            None
        );
    }

    #[test]
    fn current_meeting_attendance_comes_from_meeting_list() {
        let live = live_class(LiveDashboard {
            widget: serde_json::json!({
                "id_tm_kuliah": 9123, "id_kelas": "77", "pertemuan_ke": 15,
                "status": "sedang_berlangsung", "hadir_mhs": null,
                "tm_mulai": "2026-12-09 12:30:00"
            }),
        })
        .unwrap();
        // Match by id_tm_kuliah.
        let by_id = vec![
            serde_json::json!({"id_tm_kuliah": 9122, "pertemuan_ke": 14, "jenis_hadir": "H"}),
            serde_json::json!({"id_tm_kuliah": 9123, "pertemuan_ke": 15, "jenis_hadir": "H"}),
        ];
        assert_eq!(
            recorded_attendance_in_meetings(&live, &by_id),
            Some(Value::String("H".into()))
        );
        // Unrecorded current meeting stays None even if earlier meetings have jenis_hadir.
        let open_meeting = vec![
            serde_json::json!({"id_tm_kuliah": 9122, "pertemuan_ke": 14, "jenis_hadir": "H"}),
            serde_json::json!({"id_tm_kuliah": 9123, "pertemuan_ke": 15, "jenis_hadir": null}),
        ];
        assert_eq!(recorded_attendance_in_meetings(&live, &open_meeting), None);
        // Fallback match by pertemuan_ke when id is omitted.
        let by_number = vec![
            serde_json::json!({"pertemuan_ke": 14, "jenis_hadir": "H"}),
            serde_json::json!({"pertemuan_ke": 15, "jenis_hadir": "I"}),
        ];
        assert_eq!(
            recorded_attendance_in_meetings(&live, &by_number),
            Some(Value::String("I".into()))
        );
        // Fallback match by status == sedang_berlangsung.
        let live_no_no = live_class(LiveDashboard {
            widget: serde_json::json!({
                "id_tm_kuliah": 9123, "id_kelas": "77",
                "status": "sedang_berlangsung", "hadir_mhs": null
            }),
        })
        .unwrap();
        let by_status = vec![
            serde_json::json!({"status": "selesai", "jenis_hadir": "H"}),
            serde_json::json!({"status": "sedang_berlangsung", "jenis_hadir": "H"}),
        ];
        assert_eq!(
            recorded_attendance_in_meetings(&live_no_no, &by_status),
            Some(Value::String("H".into()))
        );
    }

    #[test]
    fn check_in_sends_what_mia_expects_after_its_checks() {
        assert_eq!(
            check_in_body("9123", "L", "042133", -7.28, 112.79).unwrap(),
            serde_json::json!({
                "jenis_hadir_tm": "L", "kode": "042133",
                "latitude": -7.28, "longitude": 112.79
            })
        );
        assert!(check_in_body("9123", "D", "12345", 0.0, 0.0).is_err());
        assert!(check_in_body("9123", "D", "12345a", 0.0, 0.0).is_err());
        assert!(
            check_in_body(
                "9123",
                "D",
                "\u{0661}\u{0662}\u{0663}\u{0664}\u{0665}\u{0666}",
                0.0,
                0.0
            )
            .is_err()
        );
        assert!(check_in_body("9123", "H", "123456", 0.0, 0.0).is_err());
        assert!(check_in_body("1/2", "L", "123456", 0.0, 0.0).is_err());
        assert!(check_in_body("9123", "L", "123456", f64::NAN, 0.0).is_err());
        assert!(check_in_body("9123", "L", "123456", 91.0, 0.0).is_err());
    }

    #[test]
    fn mia_messages_are_short_and_optional() {
        assert_eq!(
            mia_message(r#"{"message":" Kode presensi salah "}"#).as_deref(),
            Some("Kode presensi salah")
        );
        assert_eq!(
            mia_message(r#"{"message":"invalid_kode_akses"}"#).as_deref(),
            Some("Wrong attendance code. Check the 6-digit code and try again.")
        );
        assert_eq!(
            mia_message(r#"{"message":"kehadiran_mahasiswa_sudah_ditandai"}"#).as_deref(),
            Some("You've already checked in to this class.")
        );
        assert_eq!(
            mia_message(r#"{"message":"pertemuan_sudah_selesai"}"#).as_deref(),
            Some("Check-in for this class is closed.")
        );
        assert_eq!(
            mia_message(r#"{"message":"custom_presensi_error"}"#).as_deref(),
            Some("Custom presensi error.")
        );
        assert_eq!(mia_message(r#"{"message":""}"#), None);
        assert_eq!(mia_message("<html>"), None);
        let long = format!(r#"{{"message":"{}"}}"#, "x".repeat(400));
        assert_eq!(mia_message(&long).unwrap().len(), 300);
    }

    #[test]
    fn planned_meetings_add_up_team_teaching() {
        let detail = |plans: serde_json::Value| -> ClassDetail {
            serde_json::from_value(serde_json::json!({ "dosen_pengajar_rencana": plans })).unwrap()
        };
        assert_eq!(
            detail(serde_json::json!([{"rencana_tm": 16}])).planned(),
            Some(16)
        );
        assert_eq!(
            detail(serde_json::json!([{"rencana_tm": 8}, {"rencana_tm": "8"}])).planned(),
            Some(16)
        );
        assert_eq!(
            detail(serde_json::json!([{"rencana_tm": 16}, {"rencana_tm": 16}, {"rencana_tm": 16}]))
                .planned(),
            Some(16)
        );
        assert_eq!(detail(serde_json::json!([])).planned(), None);
    }

    #[test]
    fn meetings_keep_only_schedule_fields() {
        let meeting: Meeting = serde_json::from_value(serde_json::json!({
            "pertemuan_ke": 3, "tanggal": "2026-09-15", "jam_mulai": "07:30",
            "jam_selesai": "10:00", "jenis_hadir": "H", "topik_kuliah": "Topik",
            "topik_kuliah_en": "Topic", "ruangan": "IF-101", "dosen": "Dr. A",
            "latitude": -7.2, "longitude": 112.7, "ip_address": "10.0.0.1",
            "user_agent": "Browser"
        }))
        .unwrap();
        let out = serde_json::to_value(&meeting).unwrap();
        assert_eq!(out["pertemuan_ke"], 3.0);
        assert!(out.get("latitude").is_none());
        assert!(out.get("ip_address").is_none());
        assert!(out.get("user_agent").is_none());
    }

    #[test]
    fn transcript_payload_supplies_both_views_and_drops_identity_fields() {
        let (transcript, terms) = transcript_and_terms(serde_json::json!({
            "ipk": 3.76, "sks_lulus": "120", "nama": "Student", "nrp": "5025",
            "tgl_lahir": "2004-01-01T00:00:00Z", "tmpt_lahir": "City",
            "tahap_kuliah": [{"id_tahap_kuliah": 2, "nama": "Sarjana", "ip": 3.54, "total_sks": 48}],
            "transkrip": [
                {"kode_mk": "IF184101", "nama": "Kalkulus", "nama_en": "Calculus", "sks": 4,
                 "nilai_huruf": "A", "nilai_angka": 4, "sxn": 16, "semester": "Gasal 2022/2023",
                 "id_smt": "20221", "id_tahap_kuliah": 2},
                {"kode_mk": "X", "nama": "Zero", "sks": 0}
            ]
        }));
        assert_eq!(terms[0].ips, Some(4.0));
        let out = serde_json::to_value(transcript.unwrap()).unwrap();
        for key in ["nama", "nrp", "tgl_lahir", "tmpt_lahir"] {
            assert!(out.get(key).is_none(), "{key} must not be kept");
        }
        assert_eq!(out["sks_lulus"], 120.0);
        assert_eq!(out["transkrip"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn class_ids_must_be_safe_path_segments() {
        assert!(valid_class_id("12345"));
        assert!(valid_class_id("abc-DEF_9"));
        assert!(!valid_class_id(""));
        assert!(!valid_class_id("../stats"));
        assert!(!valid_class_id("1/2"));
        assert!(!valid_class_id("1?x=2"));
        assert!(!valid_class_id(&"9".repeat(65)));
    }

    #[test]
    fn ips_lalu_backfills_only_the_preceding_semester() {
        let previous: StudyTerm =
            serde_json::from_str(r#"{"semester_tempuh":"1","ips":null}"#).unwrap();
        let next: StudyTerm = serde_json::from_str(
            r#"{"semester_tempuh":2,"semester_id":"20252","is_created":true}"#,
        )
        .unwrap();
        let skipped: StudyTerm = serde_json::from_str(
            r#"{"semester_tempuh":3,"semester_id":"20261","is_created":true}"#,
        )
        .unwrap();
        let scored: StudyTerm =
            serde_json::from_str(r#"{"semester_tempuh":1,"ips":"0.00"}"#).unwrap();
        let detail: StudyPlanDetail = serde_json::from_str(r#"{"ips_lalu":"3.58"}"#).unwrap();

        assert_eq!(
            next.detail_for_previous(&previous).unwrap().query_value(),
            "20252"
        );
        assert!(skipped.detail_for_previous(&previous).is_none());
        assert!(next.detail_for_previous(&scored).is_none());
        assert_eq!(detail.ips_lalu, Some(3.58));
    }
}
