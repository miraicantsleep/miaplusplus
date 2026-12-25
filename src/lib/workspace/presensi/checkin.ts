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

/** The meeting still runs, and MIA has something recorded for it. */
function recorded(live: LiveClass | null | undefined): live is LiveClass {
  return (
    !!live &&
    live.status === "sedang_berlangsung" &&
    hasRecordedAttendance(live.hadir_mhs)
  );
}

/** What a lecturer records for a student who is not there: excused (izin),
 *  sick (sakit) or absent (alpa). */
const notThere = /^[ISA]$/i;

/** Checked in to the meeting that is still running. */
export function checkedIn(live: LiveClass | null | undefined): boolean {
  return recorded(live) && !notThere.test(String(live.hadir_mhs).trim());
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

/**
 * The two of MIA's reasons that the app acts on, as native code words them
 * (`friendly_mia_error` in src-tauri/src/auth/apps/mia.rs).
 */
export const checkInReasons = {
  already: "You've already checked in to this class.",
  outside:
    "Your location is outside this class's area. Wait until it's found again, then try once more.",
} as const satisfies Record<string, Message>;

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
  // MIA's own name, because the title may be the English one.
  const key = courseKey(event.courseIdentity || event.title);
  return (
    !!key &&
    [live.nama_mk, live.nama_mk_en].some(
      (name) => courseKey(name ?? "") === key,
    )
  );
}

const aroundMargin = 10 * 60_000;

/** Today's classes that run now, or start or ended within 10 minutes: the
 *  ones Presensi can have open. */
export function classesAround(
  events: AgendaEvent[],
  today: string,
  now: number,
): AgendaEvent[] {
  return events.filter(
    (event) =>
      event.kind === "class" &&
      event.date === today &&
      eventTimestamp(event) - aroundMargin <= now &&
      now <= endTimestamp(event) + aroundMargin,
  );
}

/**
 * Whether MIA++ should poll `/api/presensi/dashboard` for an open check-in:
 * only around class time, and not once MIA has the student's attendance for
 * every class of that time.
 */
export function shouldPollLiveClass(
  events: AgendaEvent[],
  today: string,
  now: number,
  live: LiveClass | null | undefined,
): boolean {
  const active = classesAround(events, today, now);
  if (!active.length) return false;
  return !(recorded(live) && active.every((event) => isLiveEvent(event, live)));
}
