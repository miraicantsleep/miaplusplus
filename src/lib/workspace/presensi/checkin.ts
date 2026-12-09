import { courseKey } from "../../components/course/key";
import { eventTimestamp, formatJakartaTime, type AgendaEvent } from "../data";
import { endTimestamp } from "../format";
import { classTitle, localizedName } from "../classroom/course-names";
import { translate, type Language, type Message } from "../../i18n/messages";

/** The class Presensi's dashboard highlights, as `mia_get_live_class` reads it. */
export type LiveClass = {
  id_tm_kuliah: string | number | null;
  id_kelas: string | number | null;
  nama_mk: string | null;
  nama_mk_en: string | null;
  kelas: string | null;
  kode_mk: string | null;
  /** "L" offline, "D" online, anything else hybrid. */
  jenis_tm: string | null;
  /** akan_datang, belum_dimulai, sedang_berlangsung, selesai or terlewat. */
  status: string | null;
  /** The student's recorded attendance; null until they check in. */
  hadir_mhs: unknown;
  tm_mulai: unknown;
};

/** How the student attends: "L" in the room, "D" online. */
export type CheckInMode = "L" | "D";

export const modeLabels: Record<CheckInMode, Message> = {
  L: "In the room",
  D: "Online",
};

/** Whether MIA's attendance value actually represents a recorded status. */
export function hasRecordedAttendance(value: unknown): boolean {
  if (value == null || value === false) return false;
  if (typeof value === "string") return value.trim().length > 0;
  if (Array.isArray(value)) return value.length > 0;
  if (typeof value === "object") return Object.keys(value).length > 0;
  return true;
}

/** MIA offers check-in only while the meeting runs and nothing is recorded. */
export function openForCheckIn(live: LiveClass | null | undefined): boolean {
  return (
    !!live &&
    live.id_tm_kuliah != null &&
    live.status === "sedang_berlangsung" &&
    !hasRecordedAttendance(live.hadir_mhs)
  );
}

/** Checked in to the meeting that is still running. */
export function checkedIn(live: LiveClass | null | undefined): boolean {
  return (
    !!live &&
    live.status === "sedang_berlangsung" &&
    hasRecordedAttendance(live.hadir_mhs)
  );
}

/** The modes MIA's form allows for the meeting's type. */
export function checkInModes(jenisTm: string | null): CheckInMode[] {
  if (jenisTm === "L") return ["L"];
  if (jenisTm === "D") return ["D"];
  return ["L", "D"];
}

export function liveTitle(
  live: LiveClass,
  language: Language = "id",
  includeSection = false,
): string {
  const name = localizedName(
    language,
    live.nama_mk,
    live.nama_mk_en,
    translate(language, "Your class"),
  );
  return includeSection ? classTitle(name, live.kelas) : name;
}

/** "HH:MM" in Jakarta time from whatever MIA sends as the start. */
export function startedAt(live: LiveClass): string | null {
  if (typeof live.tm_mulai !== "string") return null;
  const raw = live.tm_mulai.trim();
  if (!raw) return null;
  // ISO timestamps with an explicit zone (Z or ±HH:MM) convert to WIB.
  if (/[zZ]$|[+-]\d{2}:?\d{2}$/.test(raw)) {
    const parsed = Date.parse(raw);
    if (Number.isFinite(parsed)) return formatJakartaTime(new Date(parsed));
  }
  return raw.match(/\b(\d{2}):(\d{2})/)?.[0] ?? null;
}

const miaErrorMap: Record<string, Message> = {
  invalid_kode_akses:
    "Wrong attendance code. Check the 6-digit code and try again.",
  kode_akses_tidak_valid:
    "Wrong attendance code. Check the 6-digit code and try again.",
  kode_akses_salah:
    "Wrong attendance code. Check the 6-digit code and try again.",
  invalid_kode: "Wrong attendance code. Check the 6-digit code and try again.",
  invalid_code: "Wrong attendance code. Check the 6-digit code and try again.",
  kode_akses_expired:
    "This attendance code has expired. Ask your lecturer for a new one.",
  kode_akses_kadaluarsa:
    "This attendance code has expired. Ask your lecturer for a new one.",
  kode_akses_kedaluwarsa:
    "This attendance code has expired. Ask your lecturer for a new one.",
  expired_kode_akses:
    "This attendance code has expired. Ask your lecturer for a new one.",
  kode_expired:
    "This attendance code has expired. Ask your lecturer for a new one.",
  kehadiran_mahasiswa_sudah_ditandai:
    "You've already checked in to this class.",
  sudah_presensi: "You've already checked in to this class.",
  mahasiswa_sudah_presensi: "You've already checked in to this class.",
  kehadiran_sudah_dicatat: "You've already checked in to this class.",
  already_checked_in: "You've already checked in to this class.",
  pertemuan_belum_dimulai: "Check-in hasn't opened yet for this class.",
  tatap_muka_belum_dimulai: "Check-in hasn't opened yet for this class.",
  tm_belum_dimulai: "Check-in hasn't opened yet for this class.",
  presensi_belum_dibuka: "Check-in hasn't opened yet for this class.",
  pertemuan_sudah_selesai: "Check-in for this class is closed.",
  tatap_muka_sudah_selesai: "Check-in for this class is closed.",
  tm_sudah_selesai: "Check-in for this class is closed.",
  presensi_sudah_ditutup: "Check-in for this class is closed.",
  presensi_ditutup: "Check-in for this class is closed.",
  pertemuan_ditutup: "Check-in for this class is closed.",
  lokasi_diluar_jangkauan:
    "Your location is outside the allowed area for this class.",
  diluar_jangkauan: "Your location is outside the allowed area for this class.",
  diluar_radius: "Your location is outside the allowed area for this class.",
  lokasi_diluar_radius:
    "Your location is outside the allowed area for this class.",
  outside_radius: "Your location is outside the allowed area for this class.",
  invalid_location: "Your location is outside the allowed area for this class.",
  lokasi_tidak_valid:
    "Your location is outside the allowed area for this class.",
  mahasiswa_tidak_terdaftar: "You're not listed as a student in this class.",
  tidak_terdaftar: "You're not listed as a student in this class.",
  mahasiswa_bukan_peserta: "You're not listed as a student in this class.",
  jenis_hadir_tidak_valid:
    "That attendance mode isn't allowed for this meeting.",
  invalid_jenis_hadir: "That attendance mode isn't allowed for this meeting.",
  mode_tidak_valid: "That attendance mode isn't allowed for this meeting.",
  terlalu_banyak_percobaan: "Too many attempts. Wait a moment and try again.",
  too_many_attempts: "Too many attempts. Wait a moment and try again.",
};

/** Maps raw MIA snake_case Presensi codes to human-readable canonical messages. */
export function friendlyCheckInError(raw: string): string {
  const trimmed = raw.trim();
  const mapped = miaErrorMap[trimmed.toLowerCase()];
  if (mapped) return mapped;
  if (/^[a-z0-9]+(?:_[a-z0-9]+)+$/i.test(trimmed)) {
    const words = trimmed.replace(/_/g, " ");
    return `${words[0].toUpperCase()}${words.slice(1)}.`;
  }
  return trimmed;
}

/** Whether MIA reported that the student's attendance is already recorded. */
export function alreadyCheckedInError(message: string): boolean {
  return (
    friendlyCheckInError(message) === "You've already checked in to this class."
  );
}

/** A 6-digit code from typed or pasted text, as MIA requires. */
export function cleanCode(text: string): string {
  return text.replace(/\D/g, "").slice(0, 6);
}

/** Whether a timetable class is the meeting MIA has live. */
export function isLiveEvent(event: AgendaEvent, live: LiveClass): boolean {
  if (event.kind !== "class") return false;
  if (event.courseCode && live.kode_mk) {
    return (
      event.courseCode === live.kode_mk &&
      (!event.classLetter || !live.kelas || event.classLetter === live.kelas)
    );
  }
  const key = courseKey(event.title);
  return (
    !!key &&
    [live.nama_mk, live.nama_mk_en].some(
      (name) => courseKey(name ?? "") === key,
    )
  );
}

const classPollMargin = 10 * 60_000;

/**
 * Whether MIA++ should poll `/api/presensi/dashboard` for an open check-in:
 * only while a scheduled class is within 10 minutes of running, and not once
 * the student has already checked in to every class in that window.
 */
export function shouldPollLiveClass(
  events: AgendaEvent[],
  today: string,
  now: number,
  live: LiveClass | null | undefined,
): boolean {
  const active = events.filter(
    (event) =>
      event.kind === "class" &&
      event.date === today &&
      eventTimestamp(event) - classPollMargin <= now &&
      now <= endTimestamp(event) + classPollMargin,
  );
  if (!active.length) return false;
  if (checkedIn(live) && active.every((event) => isLiveEvent(event, live!))) {
    return false;
  }
  return true;
}
