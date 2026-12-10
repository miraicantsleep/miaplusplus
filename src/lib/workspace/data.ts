/** The Classroom activity behind a deadline. */
export type ActivityKind =
  "assign" | "quiz" | "forum" | "lesson" | "workshop" | "other";

/** The student's own submission, read from the assignment page. */
export type Submission =
  | "submitted"
  | "draft"
  | "not_submitted"
  | "nothing_to_submit"
  | "unknown"
  | "not_applicable";

export type AgendaEvent = {
  id: string;
  kind: "class" | "deadline";
  activity?: ActivityKind;
  submission?: Submission;
  /** Lecturers of a class, from MIA. */
  lecturers?: string[];
  /** MIA course code and class letter of a class, for finding it in Classroom. */
  courseCode?: string;
  classLetter?: string;
  /** The original title and shared course identity for matching and colour. */
  sourceCourse?: string;
  courseIdentity?: string;
  /** Classroom gave no due date; due at the end of the week it opened. */
  undated?: boolean;
  /** Undated with no opening date either: `date` and `time` mean nothing. */
  dateless?: boolean;
  title: string;
  course: string;
  date: string;
  time: string;
  endTime?: string;
  location?: string;
  description?: string;
  url?: string;
  timestamp?: number;
};

export type ClassroomDeadline = {
  id: number;
  title: string;
  course: string;
  dueAt: number;
  url: string;
  kind: ActivityKind;
  submission: Submission;
  undated?: boolean;
  dateless?: boolean;
};

/** One enrolled Classroom course and its course page. */
export type ClassroomCourse = {
  id: number;
  name: string;
  shortName: string | null;
  idNumber: string | null;
  url: string;
};

/** Deadlines from Classroom's action timeline (fast). */
export type ClassroomTimeline = {
  deadlines: ClassroomDeadline[];
  from: number;
  through: number;
  refreshedAt: number;
};

/** Submission status for those deadlines, and undated assignments. */
export type ClassroomSubmissions = {
  statuses: { id: number; submission: Submission }[];
  undated: ClassroomDeadline[];
  complete: boolean;
};

/** Already-finished dated work from the month calendars (slowest). */
export type ClassroomFinished = {
  finished: ClassroomDeadline[];
  /** False when a calendar or assignment page could not be read. */
  complete: boolean;
  /** Older work whose submission status has not been read yet. */
  olderPending?: boolean;
};

export type Announcement = {
  id: number;
  title: string;
  course: string;
  url: string;
  postedAt: string | null;
};

export type ClassroomAnnouncements = {
  posts: Announcement[];
  coursesChecked: number;
  complete: boolean;
};

type ServiceResult<T> = { Ok: T } | { Err: string };

type MiaSlot = {
  nama_hari_en: string | null;
  nama_hari: string | null;
  tanggal: string | null;
  jam_mulai: string | null;
  jam_selesai: string | null;
  kode_ruang: string | null;
  keterangan?: string | null;
  jenis?: string | null;
  topik?: string | null;
};

export type MiaLecturer = {
  nama: string | null;
  gelar_depan: string | null;
  gelar_belakang: string | null;
};

export type MiaCourse = {
  nama_mk: string;
  nama_mk_en?: string | null;
  kode_mk: string;
  kelas: string;
  jadwal_berulang: MiaSlot[];
  jadwal_khusus: MiaSlot[];
  pengajar?: MiaLecturer[];
  /** Credit load of the class this semester. */
  sks?: number | null;
};

/** "Dr. Name, S.Kom., M.Kom." from MIA's name and title parts. */
export function lecturerName(lecturer: MiaLecturer): string {
  const name = lecturer.nama?.trim();
  if (!name) return "";
  const before = lecturer.gelar_depan?.trim();
  const after = lecturer.gelar_belakang?.trim();
  return `${before ? `${before} ` : ""}${name}${after ? `, ${after}` : ""}`;
}

export type MiaProgress = {
  ipk: number | null;
  sks_lulus: number | null;
  sks_tempuh: number | null;
};

export type MiaRecord = {
  transcript: ServiceResult<Transcript>;
  history: ServiceResult<StudyTerm[]>;
};

export type StudyTerm = {
  semester_tempuh: number | null;
  ips: number | null;
};

// Building an Intl.DateTimeFormat is slow next to using one, and list views
// format thousands of dates, so each locale and option set is built once.
const formatters = new Map<string, Intl.DateTimeFormat>();
function formatter(locale: string, options: Intl.DateTimeFormatOptions) {
  const key = `${locale}|${JSON.stringify(options)}`;
  let made = formatters.get(key);
  if (!made) {
    made = new Intl.DateTimeFormat(locale, options);
    formatters.set(key, made);
  }
  return made;
}

export function jakartaToday(now = new Date()): string {
  const parts = formatter("en", {
    timeZone: "Asia/Jakarta",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).formatToParts(now);
  const part = (type: string) => parts.find((p) => p.type === type)!.value;
  return `${part("year")}-${part("month")}-${part("day")}`;
}

// Calendar arithmetic uses UTC; event times are always in Jakarta (WIB).
export function addDays(date: string, amount: number): string {
  const next = new Date(`${date}T12:00:00Z`);
  next.setUTCDate(next.getUTCDate() + amount);
  return next.toISOString().slice(0, 10);
}

export function mondayOf(date: string): string {
  const day = new Date(`${date}T12:00:00Z`).getUTCDay();
  return addDays(date, -((day + 6) % 7));
}

export function formatDay(
  date: string,
  options: Intl.DateTimeFormatOptions,
  locale = "en-GB",
) {
  return formatter(locale, {
    ...options,
    timeZone: "UTC",
  }).format(new Date(`${date}T12:00:00Z`));
}

export function eventTimestamp(event: AgendaEvent): number {
  return event.timestamp ?? Date.parse(`${event.date}T${event.time}:00+07:00`);
}

export function formatJakartaTime(date: Date) {
  return formatter("en-GB", {
    timeZone: "Asia/Jakarta",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(date);
}

/** Minutes since midnight for an "HH:MM" string. */
export function minutesOf(time: string): number {
  const [hours, minutes] = time.split(":").map(Number);
  return hours * 60 + minutes;
}

export type AxisRange = { start: number; end: number };

/** Whole-hour window that fits every class; 07:00–18:00 at minimum. */
export function axisRange(events: AgendaEvent[]): AxisRange {
  let start = 7 * 60;
  let end = 18 * 60;
  for (const event of events) {
    if (event.kind !== "class") continue;
    const from = minutesOf(event.time);
    const to = event.endTime ? minutesOf(event.endTime) : from + 50;
    start = Math.min(start, Math.floor(from / 60) * 60);
    end = Math.max(end, Math.ceil(to / 60) * 60);
  }
  return { start, end: Math.min(end, 24 * 60) };
}

export type PlacedEvent = {
  event: AgendaEvent;
  start: number;
  end: number;
  lane: number;
  lanes: number;
};

/** Place classes on the time axis, splitting overlapping ones into lanes. */
export function layoutLanes(events: AgendaEvent[]): PlacedEvent[] {
  const placed = events
    .filter((event) => event.kind === "class")
    .map((event) => {
      const start = minutesOf(event.time);
      const end = event.endTime ? minutesOf(event.endTime) : start + 50;
      return {
        event,
        start,
        end: Math.max(end, start + 30),
        lane: 0,
        lanes: 1,
      };
    })
    .sort((a, b) => a.start - b.start || b.end - a.end);
  let cluster: PlacedEvent[] = [];
  let clusterEnd = -1;
  const close = () => {
    const lanes = Math.max(1, ...cluster.map((item) => item.lane + 1));
    for (const item of cluster) item.lanes = lanes;
    cluster = [];
  };
  for (const item of placed) {
    if (item.start >= clusterEnd) close();
    const taken = new Set(
      cluster.filter((other) => other.end > item.start).map((o) => o.lane),
    );
    while (taken.has(item.lane)) item.lane++;
    cluster.push(item);
    clusterEnd = Math.max(clusterEnd, item.end);
  }
  close();
  return placed;
}

/**
 * Classroom deadlines as agenda events: the timeline first, with statuses
 * and undated assignments merged in once known, then finished work.
 */
export function assignmentEvents(
  timeline: ClassroomTimeline,
  submissions?: ClassroomSubmissions | null,
  finished?: ClassroomFinished | null,
): AgendaEvent[] {
  const statuses = new Map(
    (submissions?.statuses ?? []).map((item) => [item.id, item.submission]),
  );
  const seen = new Set<number>();
  const all = [
    ...timeline.deadlines.map((item) => ({
      ...item,
      submission: statuses.get(item.id) ?? item.submission,
    })),
    ...(submissions?.undated ?? []),
    ...(finished?.finished ?? []),
  ].filter((item) => !seen.has(item.id) && seen.add(item.id));
  return all.map(
    ({
      id,
      title,
      course,
      dueAt,
      url,
      kind,
      submission,
      undated,
      dateless,
    }) => {
      const due = new Date(dueAt * 1000);
      return {
        id: `classroom-${id}`,
        kind: "deadline",
        activity: kind,
        submission,
        undated,
        dateless,
        title,
        course,
        date: jakartaToday(due),
        time: formatJakartaTime(due),
        url,
        timestamp: due.getTime(),
      };
    },
  );
}

const weekdays = [
  ["monday", "senin"],
  ["tuesday", "selasa"],
  ["wednesday", "rabu"],
  ["thursday", "kamis"],
  ["friday", "jumat", "jum'at"],
  ["saturday", "sabtu"],
  ["sunday", "minggu", "ahad"],
];

const months = [
  ["january", "januari"],
  ["february", "februari"],
  ["march", "maret"],
  ["april"],
  ["may", "mei"],
  ["june", "juni"],
  ["july", "juli"],
  ["august", "agustus"],
  ["september"],
  ["october", "oktober"],
  ["november"],
  ["december", "desember"],
];

export function miaDate(value: string | null) {
  const text = value?.trim() ?? "";
  let date = text.match(/^\d{4}-\d{2}-\d{2}(?=$|[ T])/)?.[0];
  if (!date) {
    const numeric = text.match(/^(\d{1,2})[/-](\d{1,2})[/-](\d{4})$/);
    const named = text.match(/^(?:[\p{L}]+,? )?(\d{1,2}) (\p{L}+) (\d{4})$/u);
    const parts = numeric ?? named;
    if (!parts) return;
    const month = numeric
      ? Number(parts[2])
      : months.findIndex((names) => names.includes(parts[2].toLowerCase())) + 1;
    date = `${parts[3]}-${String(month).padStart(2, "0")}-${parts[1].padStart(2, "0")}`;
  }
  const parsed = new Date(`${date}T12:00:00Z`);
  if (
    Number.isFinite(parsed.getTime()) &&
    parsed.toISOString().startsWith(date)
  )
    return date;
}

export function miaTime(value: string | null) {
  const match = value
    ?.trim()
    .match(/^([01]?\d|2[0-3])[:.]([0-5]\d)(?::[0-5]\d)?$/);
  if (match) return `${match[1].padStart(2, "0")}:${match[2]}`;
}

/**
 * Classes from the week of `today`, and weekly ones repeated over `weeks`
 * weeks from that Monday. A dated class replaces the weekly one it falls on.
 */
export function classEvents(
  courses: MiaCourse[],
  today: string,
  weeks = 1,
): AgendaEvent[] {
  const monday = mondayOf(today);
  const events: AgendaEvent[] = [];
  for (const course of courses) {
    const specialStarts = new Set(
      course.jadwal_khusus.map(
        (slot) => `${miaDate(slot.tanggal)}T${miaTime(slot.jam_mulai)}`,
      ),
    );
    for (const [kind, slots] of [
      ["dated", course.jadwal_khusus],
      ["recurring", course.jadwal_berulang],
    ] as const) {
      slots.forEach((slot, index) => {
        const weekday = weekdays.findIndex(
          (names) =>
            names.includes(slot.nama_hari_en?.trim().toLowerCase() ?? "") ||
            names.includes(slot.nama_hari?.trim().toLowerCase() ?? ""),
        );
        const dates =
          kind === "dated"
            ? [miaDate(slot.tanggal)]
            : weekday >= 0
              ? Array.from({ length: weeks }, (_, week) =>
                  addDays(monday, weekday + 7 * week),
                )
              : [];
        const time = miaTime(slot.jam_mulai);
        const endTime = miaTime(slot.jam_selesai);
        dates.forEach((date, week) => {
          if (
            !date ||
            !time ||
            (kind === "recurring" && specialStarts.has(`${date}T${time}`))
          )
            return;
          events.push({
            id: `mia-${course.kode_mk}-${course.kelas}-${kind}-${index}${week ? `-${week}` : ""}`,
            kind: "class",
            title: course.nama_mk,
            course: course.kode_mk,
            date,
            time,
            endTime,
            location: slot.kode_ruang || undefined,
            lecturers: (course.pengajar ?? [])
              .map(lecturerName)
              .filter(Boolean),
            courseCode: course.kode_mk,
            classLetter: course.kelas,
            url: "https://mia.its.ac.id/presensi/jadwal-perkuliahan",
          });
        });
      });
    }
  }
  return events;
}

export const itsApps = [
  {
    name: "Portal",
    detail: "Your ITS services",
    url: "https://portal.its.ac.id/",
  },
  {
    name: "MIA",
    detail: "Academics & study plan",
    url: "https://mia.its.ac.id/",
  },
  {
    name: "Classroom",
    detail: "Courses & assignments",
    url: "https://classroom.its.ac.id/",
  },
  {
    name: "Kemahasiswaan",
    detail: "Activities & SKEM",
    url: "https://kemahasiswaan.its.ac.id/",
  },
] as const;

export const academicSample = {
  ipk: 3.65,
  earnedSks: 108,
};

export function createSampleEvents(today: string): AgendaEvent[] {
  const monday = mondayOf(today);
  const classes = [
    {
      offset: 0,
      course: "Rekayasa Perangkat Lunak",
      time: "07:30",
      endTime: "10:00",
      location: "IF-101",
    },
    {
      offset: 0,
      course: "Probabilitas dan Statistika",
      time: "13:00",
      endTime: "14:40",
      location: "IF-105",
    },
    {
      offset: 1,
      course: "Jaringan Komputer",
      time: "10:00",
      endTime: "12:30",
      location: "IF-102",
    },
    {
      offset: 1,
      course: "Praktikum Jaringan Komputer",
      time: "15:00",
      endTime: "17:30",
      location: "Lab NCC",
    },
    {
      offset: 2,
      course: "Interaksi Manusia dan Komputer",
      time: "09:00",
      endTime: "11:30",
      location: "IF-203",
    },
    {
      offset: 2,
      course: "Kewarganegaraan",
      time: "10:30",
      endTime: "12:10",
      location: "Tower 2 Room 4",
    },
    {
      offset: 2,
      course: "Basis Data Lanjut",
      time: "13:30",
      endTime: "16:00",
      location: "IF-105",
    },
    {
      offset: 3,
      course: "Manajemen Proyek Perangkat Lunak",
      time: "08:00",
      endTime: "10:30",
      location: "IF-201",
    },
    {
      offset: 3,
      course: "Kecerdasan Buatan",
      time: "13:00",
      endTime: "15:30",
      location: "IF-103",
    },
    {
      offset: 4,
      course: "Keamanan Informasi",
      time: "08:00",
      endTime: "10:30",
      location: "IF-102",
    },
    {
      offset: 5,
      course: "Praktikum Basis Data",
      time: "08:00",
      endTime: "11:00",
      location: "Lab RPL",
    },
    {
      offset: 4,
      course: "Bahasa Inggris",
      time: "13:00",
      endTime: "14:40",
      location: "Research Center 201",
    },
  ];
  const deadlines: {
    offset: number;
    time: string;
    title: string;
    course: string;
    activity: ActivityKind;
    submission: Submission;
    undated?: boolean;
    dateless?: boolean;
    description: string;
  }[] = [
    {
      offset: -1,
      time: "23:59",
      title: "Network analysis report",
      course: "Jaringan Komputer",
      activity: "assign",
      submission: "submitted",
      description:
        "Review the packet capture and prepare a short analysis of the network traffic.",
    },
    {
      offset: 0,
      time: "12:00",
      title: "Usability study proposal",
      course: "Interaksi Manusia dan Komputer",
      activity: "assign",
      submission: "not_submitted",
      description:
        "Outline your research question, participant criteria, and usability testing plan.",
    },
    {
      offset: 0,
      time: "23:59",
      title: "Quiz 4: hypothesis testing",
      course: "Probabilitas dan Statistika",
      activity: "quiz",
      submission: "not_applicable",
      description: "Online quiz on Classroom. One attempt, 30 minutes.",
    },
    {
      offset: 2,
      time: "17:00",
      title: "Sprint review and documentation",
      course: "Rekayasa Perangkat Lunak",
      activity: "assign",
      submission: "draft",
      description:
        "Prepare the sprint review, update the project documentation, and summarize your team's progress.",
    },
    {
      offset: 6 - ((new Date(`${today}T12:00:00Z`).getUTCDay() + 6) % 7),
      time: "23:59",
      title: "Reading reflection",
      course: "Interaksi Manusia dan Komputer",
      activity: "assign",
      submission: "not_submitted",
      undated: true,
      description:
        "Sample assignment with no due date in Classroom, shown as due at the end of the week it opened.",
    },
    {
      offset: 0,
      time: "23:59",
      title: "Lab portfolio",
      course: "Jaringan Komputer",
      activity: "assign",
      submission: "not_submitted",
      undated: true,
      dateless: true,
      description:
        "Sample assignment with no due date or opening date in Classroom.",
    },
    {
      offset: 5,
      time: "23:59",
      title: "Project risk assessment",
      course: "Manajemen Proyek Perangkat Lunak",
      activity: "assign",
      submission: "not_submitted",
      description:
        "Identify project risks and describe the mitigation plan for each risk.",
    },
  ];
  return [
    ...[
      ...classes,
      ...classes.map((item) => ({ ...item, offset: item.offset + 7 })),
    ].map((item, index): AgendaEvent => ({
      ...item,
      id: `class-${index}`,
      kind: "class",
      title: item.course,
      date: addDays(monday, item.offset),
    })),
    ...deadlines.map((item, index): AgendaEvent => ({
      ...item,
      id: `deadline-${index}`,
      kind: "deadline",
      date: addDays(today, item.offset),
    })),
  ].sort((a, b) => eventTimestamp(a) - eventTimestamp(b));
}

/* Attendance (MIA Presensi). */
export type AttendanceCourse = {
  id_kelas: string | number;
  nama_mk: string;
  nama_kelas: string | null;
  is_wajib_presensi: boolean | null;
};
/** One planned meeting of a class, from MIA Presensi. */
export type Meeting = {
  pertemuan_ke: number | null;
  tanggal: string | null;
  jam_mulai: string | null;
  jam_selesai: string | null;
  /** H present, I excused, S sick, A absent; null before it is recorded. */
  jenis_hadir: string | null;
  topik_kuliah: string | null;
  topik_kuliah_en: string | null;
  ruangan: string | null;
  dosen: string | null;
};

export type AttendanceStats = {
  hadir: number | null;
  izin: number | null;
  sakit: number | null;
  alpa: number | null;
};
export type Attendance = {
  courses: AttendanceCourse[];
  stats: AttendanceStats | null;
  /** Every class's totals, when requested with `allStats`. */
  all?: {
    id_kelas: string;
    stats: ServiceResult<AttendanceStats>;
    meetings?: ServiceResult<Meeting[]>;
    /** Meetings planned for the semester, when MIA reports it. */
    planned?: number | null;
  }[];
};

const sampleCourseNames = [
  ["Rekayasa Perangkat Lunak", "A"],
  ["Probabilitas dan Statistika", "B"],
  ["Jaringan Komputer", "A"],
  ["Interaksi Manusia dan Komputer", "B"],
  ["Basis Data Lanjut", "C"],
  ["Manajemen Proyek Perangkat Lunak", "A"],
  ["Kecerdasan Buatan", "B"],
  ["Keamanan Informasi", "A"],
  ["Kewarganegaraan", "D"],
  ["Bahasa Inggris", "F"],
] as const;

export const sampleAttendance: AttendanceCourse[] = sampleCourseNames.map(
  ([name, kelas], index) => ({
    id_kelas: `sample-${index + 1}`,
    nama_mk: name,
    nama_kelas: kelas,
    is_wajib_presensi: name !== "Bahasa Inggris",
  }),
);

/**
 * Totals for the sample workspace, one per course in `sampleCourseNames`
 * order, chosen so every attendance state shows: with 16 planned meetings
 * and an 80% minimum, three absences (alpa) are allowed.
 */
const sampleStats: AttendanceStats[] = [
  { hadir: 10, izin: 1, sakit: 0, alpa: 0 }, // safe
  { hadir: 9, izin: 0, sakit: 0, alpa: 2 }, // watch: 1 absence left
  { hadir: 8, izin: 0, sakit: 0, alpa: 3 }, // risk: no absences left
  { hadir: 7, izin: 0, sakit: 0, alpa: 4 }, // over: 1 below the minimum
  { hadir: 9, izin: 0, sakit: 1, alpa: 1 }, // safe, with a sick day
  { hadir: 5, izin: 1, sakit: 0, alpa: 5 }, // over: 2 below the minimum
  { hadir: 11, izin: 0, sakit: 0, alpa: 0 }, // perfect
  { hadir: 8, izin: 1, sakit: 0, alpa: 2 }, // watch, with an excused day
  { hadir: 2, izin: 0, sakit: 0, alpa: 0 }, // started late: few recorded
  { hadir: 8, izin: 0, sakit: 0, alpa: 3 }, // not required, still counted
];

export function sampleAttendanceStats(id: string): AttendanceStats {
  const index = Number(id.replace(/\D/g, "")) || 1;
  return sampleStats[(index - 1) % sampleStats.length];
}

/* SKEM (Kemahasiswaan). */
export const skemStatuses = {
  not_started: "Not started",
  not_submitted: "Not yet submitted",
  unavailable: "Unavailable",
  in_review: "In review",
  approved: "Approved",
  returned: "Needs revision",
  incomplete: "Requirements not met",
  unknown: "Check in StudentConnect",
} as const;

/** The current semester's Rencana SKEM / Konversi, separate from its application. */
export const skemPlanStatuses = {
  not_started: "No plan yet",
  submitted: "Plan submitted",
  approved: "Plan approved",
  unknown: "Plan status unclear",
} as const;

export type SkemPlan = {
  status: keyof typeof skemPlanStatuses;
  semester: number | null;
  activities: number | null;
  url: string;
};

export type SkemSemester = {
  semester: number;
  status: keyof typeof skemStatuses;
  credits?: number | null;
  ip?: number | null;
};

export type SkemProgress = {
  credits: number | null;
  target?: number | null;
  ipk: number | null;
  complete: boolean | null;
  currentSemester?: number | null;
  semesters?: SkemSemester[];
  applicationUrl?: string | null;
  /** "Status Kelulusan SKEM Anda" from Kemahasiswaan. */
  requirements?: SkemRequirement[];
  plan?: SkemPlan | null;
};

export type SkemRequirement = {
  label: string;
  hint: string | null;
  met: boolean;
};

export const skemSample: SkemProgress = {
  credits: 112.5,
  target: 150,
  ipk: 3.2,
  complete: false,
  currentSemester: 5,
  semesters: [
    { semester: 1, status: "unavailable" },
    { semester: 2, status: "approved", credits: 35, ip: 3.15 },
    { semester: 3, status: "approved", credits: 42, ip: 3.28 },
    { semester: 4, status: "in_review" },
    { semester: 5, status: "not_submitted", credits: 28, ip: 2.6 },
    { semester: 6, status: "not_started" },
  ],
  plan: {
    status: "submitted",
    semester: 5,
    activities: 4,
    url: "https://kemahasiswaan.its.ac.id/rencana-skem/mbkm/mahasiswa",
  },
  requirements: [
    {
      label: "Memiliki minimal 1 buah kegiatan PKM",
      hint: "Portofolio kompetisi PKM yang telah diajukan ke dalam SKEM",
      met: true,
    },
    {
      label: "Memiliki minimal 2 buah kegiatan olahraga",
      hint: "Portofolio olahraga yang telah diajukan ke dalam SKEM",
      met: false,
    },
    { label: "IP Minimal Kelulusan SKEM adalah 2.1", hint: null, met: true },
    {
      label: "Total kredit yang harus dicapai minimum 150",
      hint: null,
      met: false,
    },
    { label: "Total semester minimum 6 semester", hint: null, met: false },
  ],
};

/** IPS per semester for the sample workspace. */
export const ipsSample = [3.4, 3.55, 3.36, 3.82, 3.71, 3.91];

/* Classroom announcements (sample). */
export function sampleAnnouncements(today: string): ClassroomAnnouncements {
  return {
    coursesChecked: 4,
    complete: true,
    posts: [
      {
        id: 1,
        title: "Quiz 4 moved to Thursday",
        course: "Probabilitas dan Statistika",
        url: "",
        postedAt: `${addDays(today, -1)}T09:00:00+07:00`,
      },
      {
        id: 2,
        title: "Lab session replaced with an online meeting",
        course: "Jaringan Komputer",
        url: "",
        postedAt: `${addDays(today, -3)}T14:30:00+07:00`,
      },
      {
        id: 3,
        title: "Sprint review groups are out",
        course: "Rekayasa Perangkat Lunak",
        url: "",
        postedAt: null,
      },
    ],
  };
}

/* MIA transcript (sample). */
export type TranscriptCourse = {
  kode_mk: string | null;
  nama: string | null;
  nama_en: string | null;
  sks: number | null;
  nilai_huruf: string | null;
  nilai_angka: number | null;
  semester: string | null;
  id_smt: string | number | null;
  id_tahap_kuliah: number | null;
};

export type Transcript = {
  ipk: number | null;
  sks_lulus: number | null;
  sks_tempuh: number | null;
  tahap_kuliah:
    | {
        id_tahap_kuliah: number | null;
        nama: string | null;
        ip: number | null;
        total_sks: number | null;
      }[]
    | null;
  transkrip: TranscriptCourse[];
};

export function sampleTranscript(): Transcript {
  const rows: [string, string, number, string, number, string, string][] = [
    ["SM234101", "Calculus 1", 4, "A", 4, "Gasal 2023/2024", "20231"],
    [
      "IF234102",
      "Programming Fundamentals",
      4,
      "AB",
      3.5,
      "Gasal 2023/2024",
      "20231",
    ],
    ["SF234103", "Physics 1", 3, "B", 3, "Gasal 2023/2024", "20231"],
    ["UG234104", "English", 2, "A", 4, "Gasal 2023/2024", "20231"],
    ["SM234201", "Calculus 2", 3, "BC", 2.5, "Genap 2023/2024", "20232"],
    ["IF234202", "Data Structures", 4, "A", 4, "Genap 2023/2024", "20232"],
    [
      "IF234203",
      "Discrete Mathematics",
      3,
      "AB",
      3.5,
      "Genap 2023/2024",
      "20232",
    ],
    ["IF234301", "Databases", 4, "A", 4, "Gasal 2024/2025", "20241"],
    [
      "IF234302",
      "Computer Organisation",
      3,
      "C",
      2,
      "Gasal 2024/2025",
      "20241",
    ],
    [
      "IF234303",
      "Probability and Statistics",
      3,
      "AB",
      3.5,
      "Gasal 2024/2025",
      "20241",
    ],
  ];
  const transkrip = rows.map(
    ([kode, name, sks, letter, points, semester, smt]): TranscriptCourse => ({
      kode_mk: kode,
      nama: name,
      nama_en: name,
      sks,
      nilai_huruf: letter,
      nilai_angka: points,
      semester,
      id_smt: smt,
      id_tahap_kuliah: 2,
    }),
  );
  const sks = transkrip.reduce((sum, c) => sum + (c.sks ?? 0), 0);
  const points = transkrip.reduce(
    (sum, c) => sum + (c.sks ?? 0) * (c.nilai_angka ?? 0),
    0,
  );
  return {
    // The sample has no MIA-reported IPK, so the panel works one out from
    // the grades and says so, instead of contradicting the record's IPK.
    ipk: null,
    sks_lulus: sks,
    sks_tempuh: sks,
    tahap_kuliah: [
      { id_tahap_kuliah: 2, nama: "Sarjana", ip: points / sks, total_sks: sks },
    ],
    transkrip,
  };
}

/** Sixteen planned meetings for a sample class, recorded up to week 11. */
export function sampleMeetings(id: string, today: string): Meeting[] {
  const stats = sampleAttendanceStats(id);
  const codes = [
    ...Array(stats.hadir ?? 0).fill("H"),
    ...Array(stats.izin ?? 0).fill("I"),
    ...Array(stats.sakit ?? 0).fill("S"),
    ...Array(stats.alpa ?? 0).fill("A"),
  ];
  // Spread the non-present meetings through the semester.
  codes.sort((a, b) => (a === "H" ? 0 : 1) - (b === "H" ? 0 : 1));
  const recorded = [...codes.filter((c) => c === "H")];
  codes
    .filter((c) => c !== "H")
    .forEach((c, i) => recorded.splice(3 + i * 3, 0, c));
  const first = addDays(mondayOf(today), -7 * (recorded.length - 1));
  return Array.from({ length: 16 }, (_, index): Meeting => ({
    pertemuan_ke: index + 1,
    tanggal: addDays(first, index * 7),
    jam_mulai: "07:30",
    jam_selesai: "10:00",
    jenis_hadir: recorded[index] ?? null,
    topik_kuliah:
      index < recorded.length ? `Topik pertemuan ${index + 1}` : null,
    topik_kuliah_en: index < recorded.length ? `Week ${index + 1} topic` : null,
    ruangan: "IF-101",
    dosen: "Sample lecturer",
  }));
}
