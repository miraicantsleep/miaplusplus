import { getContext, setContext, untrack } from "svelte";
import { errorMessage } from "$lib/errors";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import { goto } from "$app/navigation";
import { invoke } from "@tauri-apps/api/core";
import { openExternalUrl } from "$lib/open-url";
import { toast } from "svelte-sonner";
import { AuthSession } from "$lib/auth.svelte";
import { locale, t } from "$lib/i18n/locale.svelte";
import {
  courseText,
  registerCourses,
} from "$lib/components/course/courses.svelte";
import { semesterClasses } from "./schedule/semester";
import {
  collectExams,
  examOver,
  sampleExams,
  upcomingExams,
} from "./schedule/exams";
import { skemRequiredFor } from "./record/record";
import { DashboardSource } from "./source.svelte";
import {
  awaitsLive,
  awaitsNewer,
  dueOnReturn,
  dueWhileIdle,
  idleCheck,
  mayTry,
} from "./freshness";
import { shouldReconnect } from "./reconnect";
import { isTyping } from "./keys";
import { packSnapshot, unpackSnapshot, type Snapshot } from "./snapshot";
import { CourseNames, sampleEnglishNames } from "./classroom/course-names";
import {
  mergeAnnouncements,
  mergeFinished,
  mergeSubmissions,
  newerMaterials,
} from "./classroom/partial";
import { courseOf, endTimestamp } from "./format";
import { android } from "$lib/platform";
import { notifications } from "./notify/notifications.svelte";
import {
  classEntries,
  deadlineEntries,
  timetableSlots,
} from "./calendar/entries";
import { phoneCalendar, type CalendarPlan } from "./calendar/phone.svelte";
import { backgroundConfig, backgroundCourseNames } from "./notify/background";
import { updates } from "$lib/updates/updates.svelte";
import { tray } from "./tray.svelte";
import {
  checkInNotices,
  dueNotices,
  materialIds,
  materialPollInterval,
  newMaterialNotices,
  plannedNotices,
} from "./notify/notify";
import {
  checkInReasons,
  classesAround,
  hasRecordedAttendance,
  isLiveEvent,
  openForCheckIn,
  shouldPollLiveClass,
  type CheckInMode,
  type LiveClass,
} from "./presensi/checkin";
import {
  sampleMaterials,
  type ClassroomMaterials,
} from "./materials/materials";
import { stillOpen } from "./assignments/status";
import type { Position } from "./presensi/location";
import {
  attendanceMinimum,
  attendanceRisk,
  attendanceSummary,
  semesterMeetings,
  type AttendanceRisk,
} from "./presensi/presensi";
import {
  addDays,
  assignmentEvents,
  classEvents,
  createSampleEvents,
  eventTimestamp,
  formatJakartaTime,
  jakartaToday,
  mondayOf,
  sampleAnnouncements,
  sampleAttendance,
  sampleAttendanceStats,
  sampleMeetings,
  type AgendaEvent,
  type Attendance,
  type AttendanceCourse,
  type AttendanceStats,
  type ClassroomAnnouncements,
  type ClassroomCourse,
  type ClassroomFinished,
  type ClassroomSubmissions,
  type ClassroomTimeline,
  type Meeting,
  type MiaCourse,
  type MiaProgress,
  type MiaRecord,
  type SkemProgress,
  type StudyTerm,
  type Transcript,
} from "./data";

/** The six places in the workspace, in navigation order. */
export const sections = [
  {
    id: "today",
    href: "/dashboard",
    label: "Today",
    icon: "sun-horizon",
    key: "T",
    description: "What's next and what's due",
  },
  {
    id: "schedule",
    href: "/schedule",
    label: "Schedule",
    icon: "calendar-dots",
    key: "S",
    description: "Classes and deadlines by week",
  },
  {
    id: "assignments",
    href: "/assignments",
    label: "Assignments",
    shortLabel: "Tasks",
    icon: "clipboard-text",
    key: "A",
    description: "Classroom deadlines",
  },
  {
    id: "materials",
    href: "/materials",
    label: "Materials",
    icon: "books",
    key: "M",
    description: "What lecturers posted in Classroom",
  },
  {
    id: "presensi",
    href: "/presensi",
    label: "Presensi",
    icon: "user-check",
    key: "P",
    description: "Attendance by course",
  },
  {
    id: "record",
    href: "/record",
    label: "Record",
    icon: "graduation-cap",
    key: "R",
    description: "IPK, SKS and SKEM",
  },
] as const;

export type SectionId = (typeof sections)[number]["id"];
export type ScheduleView = "timeline" | "week" | "day" | "month" | "agenda";
/** What can open over a page. */
export type Overlay =
  | "command"
  | "event"
  | "account"
  | "shortcuts"
  | "logout"
  | "check-in"
  | "startup"
  | "phone-calendar";
type AttendanceDetail = {
  loading: boolean;
  error: string;
  stats: AttendanceStats | null;
};

export class Workspace {
  auth = new AuthSession();
  /** Derived, so what depends on it runs again when the student signs in or
   *  out, and not each time one service reports a new state. */
  signedIn = $derived(this.auth.status.state === "signed_in");
  /** There is somebody's data to show: the student is signed in, or what was
   *  saved last stands in while ITS cannot be reached. */
  hasAccount = $derived(this.signedIn || this.auth.offline);
  classroom = new DashboardSource<ClassroomTimeline>(
    "classroom_get_timeline",
    "Classroom",
  );
  timetable = new DashboardSource<MiaCourse[]>(
    "mia_get_schedule",
    "the timetable",
  );
  academicProgress = new DashboardSource<MiaProgress | null>(
    "mia_get_progress",
    "academic progress",
  );
  week = new DashboardSource<number | null>(
    "mia_get_teaching_week",
    "the teaching week",
  );
  record = new DashboardSource<MiaRecord>("mia_get_record", "the MIA record", {
    receive: (data) => {
      if ("Ok" in data.transcript) this.transcript = data.transcript.Ok;
      if ("Ok" in data.history) this.history = data.history.Ok;
    },
  });
  history = $state.raw<StudyTerm[]>();
  transcript = $state.raw<Transcript | null>(null);
  skem = new DashboardSource<SkemProgress>("skem_get_progress", "SKEM");
  attendance = new DashboardSource<Attendance>(
    "mia_get_attendance",
    "Presensi",
    { receive: (data, previous) => this.#acceptAttendance(data, previous) },
  );
  #attendanceDetails = new SvelteMap<string, AttendanceDetail>();
  classroomSubmissions = new DashboardSource<ClassroomSubmissions>(
    "classroom_get_submissions",
    "Classroom submissions",
    {
      partialMessage: (data) =>
        data.complete
          ? ""
          : "Some submission statuses or undated assignments could not be loaded.",
      merge: mergeSubmissions,
    },
  );
  classroomFinished = new DashboardSource<ClassroomFinished>(
    "classroom_get_finished",
    "finished Classroom work",
    {
      partialMessage: (data) =>
        data.complete
          ? ""
          : "Some finished work or submission statuses could not be loaded.",
      merge: mergeFinished,
    },
  );
  announcements = new DashboardSource<ClassroomAnnouncements>(
    "classroom_get_announcements",
    "Classroom announcements",
    {
      partialMessage: (data) =>
        data.complete
          ? ""
          : "Announcements from some courses could not be loaded.",
      merge: mergeAnnouncements,
    },
  );
  materials = new DashboardSource<ClassroomMaterials>(
    "classroom_get_materials",
    "Classroom materials",
    {
      partialMessage: (data) =>
        data.complete ? "" : "Materials from some courses could not be loaded.",
      merge: newerMaterials,
    },
  );
  /** Enrolled Classroom courses, for a class's "Open in Classroom". */
  classroomCourses = new DashboardSource<ClassroomCourse[]>(
    "classroom_get_courses",
    "Classroom courses",
  );
  /** The class Presensi has open now, polled only around class time. */
  liveClass = new DashboardSource<LiveClass | null>(
    "mia_get_live_class",
    "the Presensi class in progress",
  );
  #demoCheckedIn = $state(false);
  /** Meetings confirmed checked in during this session, even if MIA's
   *  dashboard widget still returns `hadir_mhs: null` for a while. */
  #checkedInMeetings = new SvelteSet<string>();
  /** Sample data only: `?live` in the URL pretends a class runs now. */
  #demoLive = $state(false);
  #classroomSources = [
    this.classroom,
    this.classroomSubmissions,
    this.announcements,
    this.materials,
    this.classroomFinished,
    this.classroomCourses,
  ];
  #miaSources = [
    this.timetable,
    this.academicProgress,
    this.week,
    this.record,
    this.attendance,
  ];
  #sources = [...this.#classroomSources, ...this.#miaSources, this.skem];
  #classroomRun = $state.raw<Promise<void> | null>(null);
  #classroomRevision = 0;
  #wantAnnouncements = false;
  #wantMaterials = false;
  /** Services that have connected since signing in. */
  #worked = new Set<string>();
  /** A sign-out that did not finish has dropped the services. They stay so
   *  until the student connects them again. */
  #dropped = false;
  /** When each failed service was last asked to connect again. */
  #reconnectedAt = new Map<string, number>();
  #snapshotUser: string | null = null;
  /** The saved data has been looked for, found or not. */
  #restored = $state(false);
  #snapshotTimer: ReturnType<typeof setTimeout> | null = null;
  #snapshotLastSaved = 0;

  mounted = $state(false);
  now = $state(Date.now());

  /* Overlays and chrome. */
  /** One at a time, and kept here only, so the overlays, the keyboard
   *  shortcuts and Android's back button always agree on what is open. */
  overlay = $state<Overlay | null>(null);
  overlayOpen = $derived(this.overlay !== null || updates.open);
  #show(name: Overlay, open: boolean) {
    if (open) this.overlay = name;
    else if (this.overlay === name) this.overlay = null;
  }
  closeOverlay() {
    this.overlay = null;
    updates.open = false;
  }
  get commandOpen() {
    return this.overlay === "command";
  }
  set commandOpen(open) {
    this.#show("command", open);
  }
  get sheetOpen() {
    return this.overlay === "event";
  }
  set sheetOpen(open) {
    this.#show("event", open);
  }
  get accountOpen() {
    return this.overlay === "account";
  }
  set accountOpen(open) {
    this.#show("account", open);
  }
  get shortcutsOpen() {
    return this.overlay === "shortcuts";
  }
  set shortcutsOpen(open) {
    this.#show("shortcuts", open);
  }
  get logoutOpen() {
    return this.overlay === "logout";
  }
  set logoutOpen(open) {
    this.#show("logout", open);
  }
  get checkInOpen() {
    return this.overlay === "check-in";
  }
  set checkInOpen(open) {
    this.#show("check-in", open);
  }
  get startupOpen() {
    return this.overlay === "startup";
  }
  set startupOpen(open) {
    // Only an answer counts, not another dialog that takes its place.
    if (!open && this.startupOpen) tray.asked();
    this.#show("startup", open);
  }
  get phoneCalendarOpen() {
    return this.overlay === "phone-calendar";
  }
  set phoneCalendarOpen(open) {
    this.#show("phone-calendar", open);
  }
  #opened = $state.raw<AgendaEvent | null>(null);
  /**
   * What the event sheet shows. A deadline is looked up again, so a status
   * that arrives while its sheet is open shows there too. A class stays as it
   * was opened: its id is a place in the week, the same in every week.
   */
  #selected = $derived.by(() => {
    const opened = this.#opened;
    if (opened?.kind !== "deadline") return opened;
    return this.#allEvents.find((event) => event.id === opened.id) ?? opened;
  });
  get selected(): AgendaEvent | null {
    return this.#selected;
  }
  set selected(event) {
    this.#opened = event;
  }
  sidebarCollapsed = $state(false);
  /** Tablet widths always show the icon rail. */
  railOnly = $state(false);
  /** True between "G" and the key that completes a go-to shortcut. */
  keyLeader = $state(false);

  /** Phones open the schedule as a list; wider screens as the timeline. */
  #scheduleView: ScheduleView = "timeline";
  /* Schedule context survives moving between pages. */
  schedule = $state<{
    view: ScheduleView;
    date?: string;
    classes: boolean;
    deadlines: boolean;
  }>({ view: "timeline", classes: true, deadlines: true });

  /**
   * Sets what Schedule opens on. Always the whole of it: what another link or
   * an earlier visit hid must not hide what this one leads to.
   */
  showSchedule(
    target: {
      date?: string;
      view?: ScheduleView;
      only?: "classes" | "deadlines";
    } = {},
  ) {
    // Into the same object: the page may be open already and reads from it.
    Object.assign(this.schedule, {
      view: target.view ?? this.#scheduleView,
      date: target.date,
      classes: target.only !== "deadlines",
      deadlines: target.only !== "classes",
    });
  }

  demo = $derived(this.mounted && !this.auth.native);
  ready = $derived(
    this.demo ||
      this.signedIn ||
      this.auth.status.state === "signing_out" ||
      // Only with the saved data in: before that every page would say that it
      // has none.
      (this.auth.offline && this.#restored),
  );
  today = $derived(jakartaToday(new Date(this.now)));

  classroomState = $derived(this.#appState("classroom"));
  miaState = $derived(this.#appState("mia"));
  skemState = $derived(this.#appState("kemahasiswaan"));
  /** "S1", "S2", "S3", "D3" or "D4" from MIA; null when MIA did not say. */
  degree = $derived(this.demo ? "S1" : (this.auth.status.degree ?? null));
  /** SKEM is a graduation requirement for Sarjana and Sarjana Terapan only
   *  (Peraturan Rektor ITS 33/2025, Pasal 1 and 71). Null when unknown. */
  skemRequired = $derived(skemRequiredFor(this.degree));
  connecting = $derived(
    this.auth.status.apps.some((app) => app.state === "checking"),
  );
  /** Services that failed and matter to this student: S2 and S3 students
   *  have no SKEM, so a Kemahasiswaan failure is not theirs to fix. */
  failedApps = $derived(
    this.auth.status.apps.filter(
      (app) =>
        app.state === "failed" &&
        !(app.app === "kemahasiswaan" && this.skemRequired === false),
    ),
  );

  timeline = $derived(this.classroom.data);
  courses = $derived(this.timetable.data);
  courseNames = $derived(
    new CourseNames(
      this.demo
        ? Object.entries(sampleEnglishNames).map(([nama_mk, nama_mk_en]) => ({
            nama_mk,
            nama_mk_en,
            kode_mk: "",
            kelas: "",
          }))
        : (this.courses ?? []),
      this.classroomCourses.data ?? [],
    ),
  );

  eventName(event: AgendaEvent) {
    return this.courseNames.event(locale.language, event);
  }

  attendanceName(course: AttendanceCourse) {
    return this.courseNames.attendance(locale.language, course);
  }

  classroomName(course: string) {
    return this.courseNames.classroomName(locale.language, course);
  }

  /** What a Classroom course's tag goes by, whatever it is called on screen:
   *  the name its classes have. */
  classroomIdentity(course: string) {
    return this.courseNames.classroomIdentity(course);
  }

  /** What a Classroom course is found by in a search. */
  classroomText(course: string) {
    return courseText(
      this.classroomIdentity(course),
      this.courseNames.classroomName("en", course),
      this.courseNames.classroomName("id", course),
      course,
    );
  }

  /* What the pages list: Classroom's and MIA's own data, or the samples. */
  courseMaterials = $derived(
    this.demo ? sampleMaterials() : this.materials.data,
  );
  attendanceCourses = $derived(
    this.demo ? sampleAttendance : (this.attendance.data?.courses ?? null),
  );
  /** Null as well after an incomplete answer without posts: the forum that
   *  could not be read may be the one that has them. */
  posts = $derived.by(() => {
    if (this.demo) return sampleAnnouncements(this.today).posts;
    const data = this.announcements.data;
    return data && (data.complete || data.posts.length) ? data.posts : null;
  });
  /** Nothing to show yet, and nothing has gone wrong: still on its way. */
  #pending(source: { data: unknown; error: string }, state?: string) {
    return !this.demo && !source.data && !source.error && state !== "failed";
  }
  materialsLoading = $derived(
    this.#pending(this.materials, this.classroomState),
  );
  announcementsLoading = $derived(
    this.#pending(
      { data: this.posts, error: this.announcements.error },
      this.classroomState,
    ),
  );
  attendanceLoading = $derived(this.#pending(this.attendance, this.miaState));

  progress = $derived(this.academicProgress.data);
  progressLoading = $derived(
    !this.demo &&
      this.academicProgress.updatedAt === null &&
      !this.academicProgress.error &&
      this.miaState !== "failed",
  );
  transcriptError = $derived(
    this.record.loading
      ? ""
      : this.record.error ||
          (this.record.data && "Err" in this.record.data.transcript
            ? this.record.data.transcript.Err
            : ""),
  );
  historyError = $derived(
    this.record.loading
      ? ""
      : this.record.error ||
          (this.record.data && "Err" in this.record.data.history
            ? this.record.data.history.Err
            : ""),
  );
  historyLoading = $derived(
    !this.demo &&
      !this.history &&
      !this.historyError &&
      this.miaState !== "failed",
  );
  /** The lecture week, while it is still the week MIA said it in. */
  teachingWeek = $derived.by(() => {
    if (this.demo) return 12;
    const { data, updatedAt } = this.week;
    return updatedAt !== null &&
      jakartaToday(new Date(updatedAt)) >= mondayOf(this.today)
      ? data
      : null;
  });

  #allEvents = $derived.by(() => {
    const events = this.demo
      ? createSampleEvents(this.today)
      : [
          ...(this.timeline
            ? assignmentEvents(
                this.timeline,
                this.classroomSubmissions.data,
                this.classroomFinished.data,
              )
            : []),
          ...(this.courses ? classEvents(this.courses, this.today) : []),
        ].sort((a, b) => eventTimestamp(a) - eventTimestamp(b));
    return events.map((event) => this.eventName(event));
  });
  /** Everything with a real date. Dateless work is kept apart. */
  events = $derived(this.#allEvents.filter((event) => !event.dateless));
  /**
   * The same with next week's classes as well: a search finds a class that
   * is over for this week where it is next, and the reminders Android plans
   * a week ahead run into the next one. Only classes the calendar has, as it
   * knows when the lectures are over.
   */
  nearEvents = $derived.by(() => {
    if (this.demo || !this.courses) return this.events;
    const start = (event: AgendaEvent) =>
      `${event.courseCode}|${event.classLetter}|${event.date}|${event.time}`;
    const held = new Set(this.calendarEvents.map(start));
    return [
      ...this.events.filter((event) => event.kind !== "class"),
      ...classEvents(this.courses, this.today, 2)
        .filter((event) => held.has(start(event)))
        .map((event) => this.eventName(event)),
    ].sort((a, b) => eventTimestamp(a) - eventTimestamp(b));
  });
  /**
   * Open assignments Classroom gives no date for at all: no due date and no
   * opening date. Listed apart, never placed on a day.
   */
  datelessDeadlines = $derived(
    this.#allEvents
      .filter((event) => event.dateless)
      .sort(
        (a, b) =>
          a.course.localeCompare(b.course) || a.title.localeCompare(b.title),
      ),
  );
  classes = $derived(this.events.filter((event) => event.kind === "class"));
  deadlines = $derived(
    this.events.filter((event) => event.kind === "deadline"),
  );
  /**
   * The calendar of the whole semester, for Schedule, Today and check-in:
   * classes of earlier weeks from Presensi, and of later weeks from the
   * weekly timetable, which `events` has for the current week only.
   */
  calendarEvents = $derived.by(() => {
    if (this.demo || !this.courses) return this.events;
    const attendance = this.attendance.data;
    const presensi = attendance?.all
      ? attendance.courses.map((course) => {
          const id = String(course.id_kelas);
          return {
            course,
            meetings: this.meetings(id),
            planned: this.plannedMeetings(id),
          };
        })
      : // Presensi failed or is off: no meetings to read, so every course
        // repeats its timetable. While it loads, earlier weeks wait.
        this.attendance.error || this.miaState === "failed"
        ? []
        : null;
    return [
      ...this.deadlines,
      ...semesterClasses({
        courses: this.courses,
        current: this.classes,
        presensi,
        today: this.today,
        teachingWeek: this.teachingWeek ?? null,
        language: locale.language,
      }).map((event) => this.eventName(event)),
    ].sort((a, b) => eventTimestamp(a) - eventTimestamp(b));
  });

  /** The classes Presensi can have open now. */
  #classesAround = $derived(
    classesAround(this.calendarEvents, this.today, this.now),
  );

  /** Presensi's live class; sample data uses the class running now. */
  live = $derived.by((): LiveClass | null => {
    if (!this.demo) {
      if (!this.#classesAround.length) return null;
      const data = this.liveClass.data;
      if (
        data &&
        data.id_tm_kuliah != null &&
        !hasRecordedAttendance(data.hadir_mhs) &&
        this.#checkedInMeetings.has(String(data.id_tm_kuliah))
      ) {
        return { ...data, hadir_mhs: "H" };
      }
      return data;
    }
    const running = this.calendarEvents.find(
      (event) =>
        event.kind === "class" &&
        eventTimestamp(event) <= this.now &&
        this.now < endTimestamp(event),
    );
    // `?live` borrows today's first class, or any, when none is running.
    const event =
      running ??
      (this.#demoLive
        ? (this.calendarEvents.find(
            (event) => event.kind === "class" && event.date === this.today,
          ) ?? this.calendarEvents.find((event) => event.kind === "class"))
        : undefined);
    if (!event) return null;
    return {
      id_tm_kuliah: 1,
      id_kelas: 1,
      // Like MIA's own feed: nama_mk is the Indonesian name, the course's
      // identity for its tag; the title is already in the reader's language.
      nama_mk: event.courseIdentity || event.title,
      nama_mk_en: event.title,
      kelas: event.classLetter ?? "A",
      kode_mk: event.courseCode ?? null,
      jenis_tm: "H",
      status: "sedang_berlangsung",
      hadir_mhs: this.#demoCheckedIn ? "H" : null,
      tm_mulai: running
        ? event.time
        : formatJakartaTime(new Date(this.now - 10 * 60_000)),
    };
  });

  /** Poll Presensi only around class time, stopping once checked in for it. */
  pollLiveClass = $derived(
    shouldPollLiveClass(this.calendarEvents, this.today, this.now, this.live),
  );

  /** The timetable class matching Presensi's live class. Of two sessions in a
   *  row it is the one that is not over yet. */
  liveEvent = $derived.by(() => {
    const live = this.live;
    if (!live) return undefined;
    const found = this.#classesAround.filter((event) =>
      isLiveEvent(event, live),
    );
    return found.find((event) => this.now < endTimestamp(event)) ?? found[0];
  });

  /**
   * Records the student as present in MIA. Throws MIA's reason, or ours,
   * as a string for the dialog to show.
   */
  async checkIn(code: string, mode: CheckInMode, position: Position) {
    const live = this.live;
    if (!live || !openForCheckIn(live))
      throw "Check-in for this class is no longer open in MIA.";
    if (this.demo) {
      await new Promise((resolve) => setTimeout(resolve, 700));
      if (code === "000000")
        throw "Kode presensi tidak valid. (Sample data: any other code works.)";
      this.#demoCheckedIn = true;
      return;
    }
    const meetingId = String(live.id_tm_kuliah);
    try {
      await invoke("mia_check_in", {
        meetingId,
        mode,
        code,
        latitude: position.latitude,
        longitude: position.longitude,
      });
    } catch (reason) {
      if (reason === checkInReasons.already) {
        this.#checkedInMeetings.add(meetingId);
        void this.liveClass.load();
        void this.loadAttendance();
      }
      throw reason;
    }
    this.#checkedInMeetings.add(meetingId);
    await this.liveClass.load();
    void this.loadAttendance();
  }
  /** Upcoming UTS/UAS exams and special dated sessions from MIA, Presensi & Classroom. */
  exams = $derived.by(() => {
    if (this.demo) return sampleExams(this.today);
    return upcomingExams(
      collectExams({
        courses: this.timetable.data ?? [],
        attendance: this.attendance.data,
        deadlines: this.deadlines,
        language: locale.language,
      }),
      this.today,
    );
  });

  /** Exams still ahead in the next 14 days, surfaced on Today. */
  soonExams = $derived(
    upcomingExams(this.exams, this.today, 14).filter(
      (exam) => !examOver(exam, this.now),
    ),
  );

  upcomingDeadlines = $derived(
    this.deadlines.filter((event) => eventTimestamp(event) >= this.now),
  );
  /** Open deadlines in the next 7 days: the count beside Assignments. */
  dueThisWeek = $derived.by(() => {
    const end = Date.parse(`${addDays(this.today, 7)}T00:00:00+07:00`);
    return this.upcomingDeadlines.filter(
      (event) => eventTimestamp(event) < end && stillOpen(event),
    ).length;
  });
  pastDeadlines = $derived(
    this.deadlines
      .filter((event) => eventTimestamp(event) < this.now)
      .reverse(),
  );

  classesReady = $derived(this.demo || !!this.courses);
  deadlinesReady = $derived(this.demo || !!this.timeline);
  /** Both halves of the calendar are in. Until then a day that looks free
   *  may not be. */
  calendarReady = $derived(this.classesReady && this.deadlinesReady);
  /**
   * Work in the last session's snapshot may be handed in or moved by now, so
   * deadline reminders wait for Classroom's first answers. When Classroom
   * cannot answer, the snapshot is the best there is.
   */
  #deadlinesSettled = $derived(
    this.classroomState === "failed" ||
      !!this.classroom.error ||
      ![this.classroom, this.classroomSubmissions, this.classroomFinished].some(
        awaitsLive,
      ),
  );
  classesLoading = $derived(this.#pending(this.timetable, this.miaState));
  deadlinesLoading = $derived(
    this.#pending(this.classroom, this.classroomState),
  );
  /** The days Classroom's deadlines are loaded for: the semester, as Moodle
   *  dates its courses. Unknown until it has answered. */
  firstDate = $derived(
    this.timeline && jakartaToday(new Date(this.timeline.from * 1000)),
  );
  lastDate = $derived(
    this.timeline && jakartaToday(new Date(this.timeline.through * 1000)),
  );

  classroomBusy = $derived(this.#classroomRun !== null);
  refreshing = $derived(
    this.classroomBusy ||
      this.#sources.some((source) => source.loading) ||
      [...this.#attendanceDetails.values()].some((detail) => detail.loading),
  );
  canRefresh = $derived(
    this.signedIn &&
      !this.refreshing &&
      !this.auth.busy &&
      [this.classroomState, this.miaState, this.skemState].includes(
        "connected",
      ),
  );
  updatedAt = $derived(
    Math.max(0, ...this.#sources.map((source) => source.updatedAt ?? 0)) ||
      null,
  );
  /** Sources whose last refresh failed, skipping SKEM where it doesn't apply. */
  #failingSources = $derived(
    this.#sources.filter(
      (source) =>
        source.error && !(source === this.skem && this.skemRequired === false),
    ),
  );
  syncFailing = $derived(this.#failingSources.length > 0);
  /** When the oldest data still on screen from a failed source was loaded,
   *  once that is a minute ago: "from now" would say nothing. */
  staleSince = $derived.by(() => {
    const oldest = Math.min(
      ...this.#failingSources
        .map((source) => source.updatedAt)
        .filter((time) => time !== null),
    );
    return this.now - oldest >= 60_000 ? oldest : null;
  });

  #appState(name: string) {
    return this.auth.status.apps.find((app) => app.app === name)?.state;
  }

  /** Wire loading, redirects and the clock. Call during component init. */
  start() {
    // Untracked: this setup must run once per workspace, never re-run.
    $effect(() =>
      untrack(() => {
        const stop = this.auth.mount();
        this.mounted = true;
        if (!this.auth.native)
          this.#demoLive = new URLSearchParams(location.search).has("live");
        if (matchMedia("(max-width: 47.99rem)").matches)
          this.schedule.view = this.#scheduleView = "agenda";
        try {
          this.sidebarCollapsed =
            localStorage.getItem("mia-sidebar") === "collapsed";
        } catch {
          // Keep the default layout.
        }
        // Everything on screen counts in minutes, so the clock ticks on the
        // minute (one wake-up a minute) and catches up when the app returns.
        let timer: ReturnType<typeof setTimeout> | undefined;
        const tick = () => {
          clearTimeout(timer);
          this.now = Date.now();
          timer = setTimeout(tick, 60_000 - (this.now % 60_000) + 50);
        };
        tick();
        const onVisible = () =>
          document.visibilityState === "visible" && tick();
        document.addEventListener("visibilitychange", onVisible);
        return () => {
          this.#clearSources();
          stop();
          clearTimeout(timer);
          document.removeEventListener("visibilitychange", onVisible);
        };
      }),
    );

    $effect(() => {
      const { state, expired } = this.auth.status;
      if (
        !this.auth.native ||
        this.hasAccount ||
        (state !== "signed_out" && state !== "error")
      )
        return;
      // When a sign-in only ran out, what the app has sent and seen for the
      // student still counts once they are back.
      if (state === "signed_out" && !expired)
        untrack(() => notifications.clearAccountData());
      void goto("/login", { replaceState: true });
    });

    $effect(() => {
      if (!this.hasAccount) {
        untrack(() => {
          this.#dropped = this.auth.status.state === "signing_out";
          this.#snapshotUser = null;
          this.#restored = false;
          this.#clearSources();
          this.selected = null;
          // The log-out dialog stays: it shows how signing out went.
          if (!this.logoutOpen) this.closeOverlay();
        });
      }
    });

    // Schedule stays where it was left, but only for that day: a window in
    // the tray would still show the week it was opened in.
    $effect(() => {
      void this.today;
      untrack(() => (this.schedule.date = undefined));
    });

    // Hydrate from the keychain-encrypted local snapshot for instant launch,
    // then refresh live in the background once services connect.
    $effect(() => {
      const user = this.auth.status.username;
      if (!this.auth.native || this.demo || !this.hasAccount || !user) return;
      if (this.#snapshotUser === user) return;
      // Nobody ever sees what was saved for somebody else.
      if (this.#snapshotUser) untrack(() => this.#clearSources());
      this.#snapshotUser = user;
      untrack(() => void this.#hydrateSnapshot(user));
    });

    // Save a debounced encrypted snapshot whenever fresh live data arrives.
    $effect(() => {
      if (!this.auth.native || this.demo || !this.signedIn) return;
      let latestLive = 0;
      for (const source of this.#sources) {
        if (!source.cached && source.updatedAt && source.updatedAt > latestLive)
          latestLive = source.updatedAt;
      }
      if (latestLive <= this.#snapshotLastSaved) return;
      untrack(() => this.#scheduleSnapshotSave(latestLive));
    });

    // Start the agenda reads before page effects ask for supporting data.
    $effect.pre(() => {
      if (!this.signedIn) return;
      if (this.classroomState === "connected")
        untrack(() => {
          void this.loadClassroom();
          this.ensureClassroomCourses();
        });
      else untrack(() => this.#invalidateClassroom());
    });
    $effect.pre(() => {
      if (!this.signedIn) return;
      if (this.miaState === "connected")
        untrack(() => void this.timetable.ensure());
      else
        untrack(() => {
          for (const source of this.#miaSources) source.invalidate();
          this.liveClass.clear();
          for (const [id, detail] of this.#attendanceDetails) {
            if (detail.loading)
              this.#attendanceDetails.set(id, { ...detail, loading: false });
          }
        });
    });
    $effect.pre(() => {
      if (this.signedIn && this.skemState !== "connected")
        untrack(() => this.skem.invalidate());
    });

    // Desktop reminders run off the clock above, never on sample data.
    $effect(() => {
      if (!this.auth.native || this.demo || !this.hasAccount) return;
      untrack(() => notifications.load());
      const { enabled, classes, deadlines, materials } = notifications.prefs;
      if (!enabled) return;
      const due = dueNotices(
        this.nearEvents,
        this.now,
        notifications.sent,
        {
          // The week decides whether there are lectures at all.
          classes: classes && !(this.teachingWeek == null && this.week.loading),
          deadlines: deadlines && this.#deadlinesSettled,
          materials,
        },
        locale.language,
      );
      due.unshift(
        ...checkInNotices(
          this.live,
          this.liveEvent ? endTimestamp(this.liveEvent) : undefined,
          this.now,
          notifications.sent,
          { classes, deadlines, materials },
          locale.language,
        ),
      );
      untrack(() => void notifications.deliver(due));
    });

    // Watch fresh live Classroom materials for new posts, never on snapshots
    // or sample data. The first live load per account seeds a quiet baseline.
    $effect(() => {
      if (!this.auth.native || this.demo || !this.signedIn) return;
      const user = this.auth.status.username;
      const data = this.materials.data;
      const updatedAt = this.materials.updatedAt;
      if (
        !user ||
        !data ||
        !data.complete ||
        this.materials.cached ||
        updatedAt === null
      )
        return;
      untrack(() => notifications.load());
      // What background checks announced is taken in first, so the app
      // does not announce it again.
      let current = true;
      void notifications.ready.then(() =>
        untrack(() => {
          if (!current) return;
          const ids = materialIds(data);
          const seen = notifications.seenMaterials(user);
          const { enabled, classes, deadlines, materials } =
            notifications.prefs;
          if (!seen) {
            notifications.rememberMaterials(user, ids);
            return;
          }
          if (enabled && materials) {
            const notices = newMaterialNotices(
              data,
              seen,
              Date.now(),
              notifications.sent,
              { classes, deadlines, materials },
              {
                language: locale.language,
                courseName: (course) => this.classroomName(course.name),
              },
            );
            notifications.rememberMaterials(user, ids);
            void notifications.deliver(notices);
            return;
          }
          // Keep the baseline current while alerts are muted so re-enabling
          // them later does not announce materials the user already viewed.
          notifications.rememberMaterials(user, ids);
        }),
      );
      return () => {
        current = false;
      };
    });

    // Poll Classroom materials every 30 minutes while material alerts are on.
    // Waits for startup Classroom fetches so launch stays fast and warm caches
    // are reused, and checks on window focus only after 30 minutes elapsed.
    $effect(() => {
      if (
        !this.auth.native ||
        this.demo ||
        !this.signedIn ||
        this.classroomState !== "connected"
      )
        return;
      untrack(() => notifications.load());
      if (!notifications.prefs.enabled || !notifications.prefs.materials)
        return;
      let active = true;
      let timer: ReturnType<typeof setTimeout> | null = null;
      const schedule = (waitFull = false) => {
        if (!active) return;
        if (timer) clearTimeout(timer);
        const last = this.materials.cached ? null : this.materials.updatedAt;
        const delay =
          waitFull || last === null
            ? materialPollInterval
            : Math.max(60_000, materialPollInterval - (Date.now() - last));
        timer = setTimeout(poll, delay);
      };
      const poll = () => {
        if (!active) return;
        // A phone does not poll in the background; coming back checks again.
        if (android && document.visibilityState === "hidden") {
          if (timer) clearTimeout(timer);
          timer = null;
          return;
        }
        if (typeof navigator !== "undefined" && navigator.onLine === false) {
          schedule(true);
          return;
        }
        const last = this.materials.cached ? null : this.materials.updatedAt;
        if (last !== null && Date.now() - last < materialPollInterval) {
          schedule();
          return;
        }
        // Every return to the app comes here, so Classroom gets a break
        // between tries while it keeps failing.
        if (!mayTry(this.materials, Date.now())) {
          schedule(true);
          return;
        }
        const before = last;
        void this.materials.load().finally(() => {
          const after = this.materials.cached ? null : this.materials.updatedAt;
          schedule(after === before);
        });
      };
      const pending = untrack(() => this.#classroomRun);
      if (pending) void pending.finally(() => untrack(poll));
      else untrack(poll);
      const onFocus = () => document.visibilityState === "visible" && poll();
      document.addEventListener("visibilitychange", onFocus);
      return () => {
        active = false;
        if (timer) clearTimeout(timer);
        document.removeEventListener("visibilitychange", onFocus);
      };
    });

    // Ask Presensi which class is open only from 10 minutes before a class
    // until 10 minutes after it, stopping once checked in for that class.
    $effect(() => {
      if (
        this.demo ||
        !this.signedIn ||
        this.miaState !== "connected" ||
        !this.pollLiveClass
      )
        return;
      const refresh = () => void this.liveClass.load();
      // Since the last try, so MIA gets the same break while it fails.
      const age = () => Date.now() - (this.liveClass.triedAt ?? 0);
      untrack(refresh);
      // In the background a phone asks every 5 minutes instead of every
      // minute, sparing the radio; returning to the app asks at once.
      const timer = setInterval(() => {
        if (android && document.visibilityState === "hidden" && age() < 300_000)
          return;
        refresh();
      }, 60_000);
      const onFocus = () =>
        document.visibilityState === "visible" && age() > 20_000 && refresh();
      document.addEventListener("visibilitychange", onFocus);
      return () => {
        clearInterval(timer);
        document.removeEventListener("visibilitychange", onFocus);
      };
    });

    // Back in the app after a while, classes and deadlines may have moved,
    // and the reminders are planned from them. A window opened from the
    // Windows tray was "visible" all along, so only its focus tells.
    $effect(() => {
      if (this.demo || !this.signedIn) return;
      const onReturn = () => {
        if (document.visibilityState === "visible") this.#catchUp();
      };
      document.addEventListener("visibilitychange", onReturn);
      window.addEventListener("focus", onReturn);
      return () => {
        document.removeEventListener("visibilitychange", onReturn);
        window.removeEventListener("focus", onReturn);
      };
    });

    // A desktop app can sit in the tray for days, and its reminders come from
    // what it has loaded. macOS would put such a page to sleep, which
    // backgroundThrottling in tauri.conf.json stops. On Android the background
    // check covers that time.
    $effect(() => {
      if (android || this.demo || !this.signedIn) return;
      const timer = setInterval(() => {
        if (navigator.onLine === false || this.auth.busy) return;
        // Out of sight nobody presses "Try again", also after a start by
        // itself where a service failed from the first moment.
        if (this.failedApps.length && !this.#dropped && !document.hasFocus())
          this.reconnect();
        else this.#reconnectExpired();
        const due = dueWhileIdle(this, Date.now());
        if (due.classroom) void this.loadClassroom();
        if (due.timetable && this.miaState === "connected")
          void this.timetable.load();
      }, idleCheck);
      return () => clearInterval(timer);
    });

    // Reminders on a computer come only while MIA++ runs, so it asks once
    // whether to start by itself: with the day on screen, nothing open and
    // nobody typing. The clock looks again every minute.
    $effect(() => {
      if (android || !this.auth.native || this.demo || !this.signedIn) return;
      if (!tray.unasked || !notifications.prefs.enabled) return;
      void this.now;
      if (isTyping({ target: document.activeElement })) return;
      if (this.calendarReady && !this.overlayOpen)
        untrack(() => (this.startupOpen = true));
    });

    // Classes and their reminders end with the lectures, on every page.
    $effect(() => this.ensureTeachingWeek());

    // ITS ends a service's session after a while. Opening it again needs
    // nothing from the student, so classes and alerts carry on by themselves.
    $effect(() => {
      if (!this.signedIn || this.auth.busy) return;
      for (const { app, state } of this.auth.status.apps) {
        if (state !== "failed") this.#dropped = false;
        if (state === "connected") this.#worked.add(app);
      }
      untrack(() => this.#reconnectExpired());
    });

    // Android also schedules the week's reminders with the OS, so they
    // arrive while the app is closed. Settle data changes before replanning.
    $effect(() => {
      if (!android || !this.auth.native || this.demo) return;
      if (this.auth.status.state === "signed_out") {
        // Reminders still hold when the sign-in only ran out.
        if (!this.auth.status.expired)
          untrack(() => {
            void notifications.schedule([]);
            void notifications.configureBackground(null);
            phoneCalendar.forget();
          });
        return;
      }
      if (!this.signedIn) return;
      const { enabled, classes, deadlines } = notifications.prefs;
      void notifications.prefs.background;
      phoneCalendar.load();
      void [phoneCalendar.prefs.calendar, phoneCalendar.prefs.deadlines];
      const known = this.calendarReady;
      const outdated =
        awaitsNewer(this.miaState, this.timetable) ||
        awaitsNewer(this.classroomState, this.classroom);
      const events = this.nearEvents;
      const language = locale.language;
      const timer = setTimeout(() => {
        if (!enabled) void notifications.schedule([]);
        // A plan replaces the last one, so without the timetable or the
        // deadlines it would cancel reminders that still hold. What Android
        // has already stays as it is until both are known.
        else if (known)
          void notifications.schedule(
            plannedNotices(
              events,
              Date.now(),
              { classes, deadlines },
              language,
            ),
            outdated,
          );
        untrack(() => void this.#saveBackground());
      }, 2_000);
      return () => clearTimeout(timer);
    });

    // The phone's own calendar follows what the app shows, once that is up to
    // date: a part still on its way would take events out for nothing.
    $effect(() => {
      if (!android || !this.auth.native || this.demo || !this.signedIn) return;
      untrack(() => phoneCalendar.load());
      if (!phoneCalendar.prefs.calendar) return;
      this.ensureAttendance();
      const plan = this.#phoneCalendarPlan();
      if (!plan) return;
      const timer = setTimeout(() => void phoneCalendar.sync(plan), 3_000);
      return () => clearTimeout(timer);
    });

    // Leaving the app is when the background check takes over, so it gets
    // the latest names and seen materials then.
    $effect(() => {
      if (!android || !this.auth.native || this.demo || !this.signedIn) return;
      const onHide = () => {
        if (document.visibilityState === "hidden")
          untrack(() => void this.#saveBackground());
      };
      document.addEventListener("visibilitychange", onHide);
      return () => document.removeEventListener("visibilitychange", onHide);
    });

    $effect.pre(() => {
      registerCourses(
        this.courses?.map((course) => course.nama_mk) ??
          this.classes.map(courseOf),
        [
          ...this.events.map(courseOf),
          ...(this.attendanceCourses ?? []).map((course) => course.nama_mk),
          ...(this.classroomCourses.data ?? []).map((course) =>
            this.classroomIdentity(course.name),
          ),
        ],
      );
    });
  }

  /** Reads again what got old while the app was out of view. */
  #catchUp() {
    if (!this.signedIn || this.auth.busy) return;
    this.#reconnectExpired();
    const due = dueOnReturn(this, Date.now());
    // Not forced: a refresh reads far more than what may have changed.
    if (due.classroom) void this.loadClassroom();
    if (
      due.materials &&
      this.#wantMaterials &&
      this.classroomState === "connected"
    )
      void this.materials.load();
    if (this.miaState !== "connected") return;
    if (due.timetable) void this.timetable.load();
    if (due.week) void this.week.load();
    if (due.attendance) void this.loadAttendance();
  }

  /** What belongs in the phone's calendar, with `null` for a part that is not
   *  known for certain now. */
  #phoneCalendarPlan(): CalendarPlan | null {
    const user = this.auth.status.username;
    if (!user) return null;
    const from = Date.parse(`${this.today}T00:00:00+07:00`);
    const live = (source: {
      loading: boolean;
      cached: boolean;
      error: string;
      updatedAt: number | null;
    }) =>
      !source.loading &&
      !source.cached &&
      !source.error &&
      source.updatedAt !== null;
    const classes =
      this.miaState === "connected" &&
      [this.timetable, this.week, this.attendance].every(live) &&
      jakartaToday(new Date(this.week.updatedAt!)) >= mondayOf(this.today) &&
      !!this.attendance.data?.all?.every(
        ({ meetings }) => meetings && "Ok" in meetings,
      );
    const deadlines =
      this.classroomState === "connected" &&
      [this.classroom, this.classroomSubmissions, this.classroomFinished].every(
        live,
      );
    if (!classes && !deadlines) return null;
    return {
      user,
      from,
      classes: classes
        ? classEntries(this.calendarEvents, this.exams, from)
        : null,
      slots: timetableSlots(this.courses ?? []),
      deadlines: !deadlines
        ? null
        : phoneCalendar.prefs.deadlines
          ? deadlineEntries(this.deadlines, from, locale.language)
          : [],
      alerts: phoneCalendar.prefs.alerts,
    };
  }

  /** Connects a service again when its session ended by itself. */
  #reconnectExpired() {
    if (
      navigator.onLine !== false &&
      shouldReconnect(
        this.auth.status.apps,
        this.#worked,
        this.#reconnectedAt,
        Date.now(),
      )
    )
      this.reconnect();
  }

  /** Hands Android's background check what it needs to plan as the app does. */
  async #saveBackground() {
    notifications.load();
    await notifications.ready;
    const user = this.auth.status.username;
    if (!user || !this.signedIn) return;
    const { enabled, classes, deadlines, materials } = notifications.prefs;
    await notifications.configureBackground(
      backgroundConfig({
        user,
        language: locale.language,
        prefs: { enabled, classes, deadlines, materials },
        courseNames: backgroundCourseNames(
          [
            ...(this.classroomCourses.data ?? []).map((course) => course.name),
            ...(this.timeline?.deadlines ?? []).map((item) => item.course),
            ...(this.materials.data?.courses ?? []).map(
              (course) => course.name,
            ),
          ],
          (name) => this.classroomName(name),
        ),
        seen: notifications.seenMaterials(user),
        calendar: phoneCalendar.prefs.calendar
          ? { deadlines: phoneCalendar.prefs.deadlines }
          : null,
      }),
    );
  }

  #snapshotMap() {
    return {
      timetable: this.timetable,
      academicProgress: this.academicProgress,
      week: this.week,
      record: this.record,
      attendance: this.attendance,
      skem: this.skem,
      classroom: this.classroom,
      classroomSubmissions: this.classroomSubmissions,
      classroomFinished: this.classroomFinished,
      announcements: this.announcements,
      materials: this.materials,
      classroomCourses: this.classroomCourses,
    } as const;
  }

  async #hydrateSnapshot(user: string) {
    try {
      const snapshot = await invoke<Snapshot | null>("snapshot_load");
      if (
        !snapshot?.data ||
        typeof snapshot.data !== "object" ||
        !this.hasAccount ||
        this.auth.status.username !== user
      )
        return;
      const sources = this.#snapshotMap() as Record<
        string,
        DashboardSource<unknown>
      >;
      for (const { name, data, readAt } of unpackSnapshot(
        snapshot,
        Object.keys(sources),
      ))
        sources[name].hydrate(data, readAt);
    } catch {
      // Snapshot is purely an optimization; live fetches still run.
    } finally {
      if (this.#snapshotUser === user) this.#restored = true;
    }
  }

  #scheduleSnapshotSave(latestLive: number) {
    if (this.#snapshotTimer) clearTimeout(this.#snapshotTimer);
    this.#snapshotTimer = setTimeout(() => {
      this.#snapshotTimer = null;
      if (!this.signedIn || this.demo || !this.auth.native) return;
      const data = packSnapshot(this.#snapshotMap());
      if (!data) return;
      this.#snapshotLastSaved = latestLive;
      void invoke("snapshot_save", { data }).catch(() => {});
    }, 1500);
  }

  #clearSources() {
    if (this.#snapshotTimer) {
      clearTimeout(this.#snapshotTimer);
      this.#snapshotTimer = null;
    }
    this.#classroomRevision++;
    this.#classroomRun = null;
    for (const source of this.#sources) source.clear();
    this.liveClass.clear();
    this.#checkedInMeetings.clear();
    this.checkInOpen = false;
    this.#attendanceDetails.clear();
    this.#wantAnnouncements = false;
    this.#wantMaterials = false;
    this.#worked.clear();
    this.#reconnectedAt.clear();
    this.transcript = null;
    this.history = undefined;
  }

  #invalidateClassroom() {
    this.#classroomRevision++;
    this.#classroomRun = null;
    for (const source of this.#classroomSources) source.invalidate();
  }

  persistSidebar() {
    try {
      localStorage.setItem(
        "mia-sidebar",
        this.sidebarCollapsed ? "collapsed" : "expanded",
      );
    } catch {
      // Not persisted; the choice still applies now.
    }
  }

  toggleSidebar() {
    this.sidebarCollapsed = !this.sidebarCollapsed;
    this.persistSidebar();
  }

  /** Load SKEM the first time the Record page asks for it. */
  ensureSkem() {
    if (
      this.signedIn &&
      this.skemState === "connected" &&
      this.skemRequired !== false
    )
      untrack(() => void this.skem.ensure());
  }

  ensureAcademicRecord() {
    if (this.signedIn && this.miaState === "connected")
      untrack(() => {
        void this.academicProgress.ensure();
        void this.record.ensure();
      });
  }

  ensureTeachingWeek() {
    if (this.signedIn && this.miaState === "connected")
      untrack(() => void this.week.ensure());
  }

  /** Every planned meeting of a class, from the bulk Presensi load. */
  meetings(id: string): Meeting[] | null {
    if (this.demo) return sampleMeetings(id, this.today);
    const item = this.#attendanceById.get(id);
    return item?.meetings && "Ok" in item.meetings ? item.meetings.Ok : null;
  }

  /** Meetings planned for a class this semester, when MIA reports it. */
  plannedMeetings(id: string): number | undefined {
    if (this.demo) return 16;
    const item = this.#attendanceById.get(id);
    return item?.planned ?? undefined;
  }

  /**
   * Classroom in order of what matters, because Moodle serves one request
   * per session at a time: deadlines (instant), then submission status and
   * undated work, then announcements if Today wants them, then finished
   * work from the calendars (slow on a fresh session).
   */
  loadClassroom(force = false) {
    return this.#runClassroom(async (current) => {
      const timeline = await this.classroom.load({ force });
      if (!current()) return;
      // The stages share one read of each course's outline and the month
      // calendars, so they run together. A refresh reloads materials once
      // Materials has been opened.
      const announcements = force || this.#wantAnnouncements;
      const watchMaterials =
        this.auth.native &&
        !this.demo &&
        notifications.prefs.enabled &&
        notifications.prefs.materials;
      await Promise.all([
        force && (this.#wantMaterials || watchMaterials)
          ? this.materials.load()
          : undefined,
        timeline ? this.#loadSubmissions(timeline) : undefined,
        announcements ? this.announcements.load() : undefined,
        timeline ? this.#loadFinished(timeline) : undefined,
        // Rust has just read the list for the deadlines, so this asks for
        // nothing more.
        force ? this.classroomCourses.load() : undefined,
      ]);
      if (current() && this.#wantAnnouncements && !announcements)
        await this.announcements.ensure();
    });
  }

  retryClassroom(stage: "submissions" | "announcements" | "finished") {
    const timeline = this.timeline;
    if (stage !== "announcements" && (!timeline || this.classroom.error))
      return this.loadClassroom();
    return this.#runClassroom(async () => {
      if (stage === "announcements") await this.announcements.load();
      else if (timeline && stage === "submissions")
        await this.#loadSubmissions(timeline);
      else if (timeline) await this.#loadFinished(timeline);
    });
  }

  /**
   * Try again for submission statuses and finished work, which the pages
   * show as one problem. Only one run goes at a time, so when both failed
   * they load together in a full one.
   */
  retryClassroomDetails() {
    const submissions = this.classroomSubmissions.error;
    if (submissions && this.classroomFinished.error)
      return this.loadClassroom();
    return this.retryClassroom(submissions ? "submissions" : "finished");
  }

  #runClassroom(run: (current: () => boolean) => Promise<void>) {
    if (!this.signedIn || this.classroomState !== "connected") return;
    if (this.#classroomRun) return this.#classroomRun;
    const revision = this.#classroomRevision;
    const current = () =>
      revision === this.#classroomRevision &&
      this.signedIn &&
      this.classroomState === "connected";
    const pending = run(current).finally(() => {
      if (this.#classroomRun === pending) this.#classroomRun = null;
    });
    this.#classroomRun = pending;
    return pending;
  }

  #loadSubmissions(timeline: ClassroomTimeline) {
    const known = timeline.deadlines
      .filter((item) => item.kind === "assign" || item.kind === "quiz")
      .map(({ id, url }) => ({ id, url }));
    return this.classroomSubmissions.load({ known });
  }

  /**
   * Finished work for the semester. Submission status for older work is a
   * page read each, so it follows in a second pass once the rest is shown.
   */
  async #loadFinished(timeline: ClassroomTimeline) {
    const known = timeline.deadlines.map((item) => item.id);
    const first = await this.classroomFinished.load({ known });
    if (first?.olderPending)
      await this.classroomFinished.load({ known, older: true });
  }

  /** Submission status is still being read from Classroom. */
  checkingSubmissions = $derived(
    !this.demo &&
      !!this.timeline &&
      !this.classroomSubmissions.data &&
      !this.classroomSubmissions.error &&
      this.classroomBusy,
  );
  classroomDetailsLoading = $derived(
    this.checkingSubmissions ||
      (!this.demo &&
        !!this.timeline &&
        !this.classroomFinished.data &&
        !this.classroomFinished.error &&
        this.classroomBusy),
  );

  /** Load the Classroom course list the first time a class asks for it. */
  ensureClassroomCourses() {
    if (this.signedIn && this.classroomState === "connected")
      untrack(() => void this.classroomCourses.ensure());
  }

  /** Load course announcements the first time Today shows them. */
  ensureAnnouncements() {
    if (!this.signedIn) return;
    this.#wantAnnouncements = true;
    if (
      this.classroomState === "connected" &&
      !this.classroomBusy &&
      this.classroom.requested &&
      !this.announcements.requested
    )
      untrack(() => void this.retryClassroom("announcements"));
  }

  /**
   * Load course materials the first time Materials is opened. It is one
   * request, so it does not wait for the rest of Classroom: Moodle answers
   * it between the others.
   */
  ensureMaterials() {
    if (!this.signedIn) return;
    this.#wantMaterials = true;
    if (this.classroomState === "connected")
      untrack(() => void this.materials.ensure());
  }

  /** Load the Presensi course list, with every class's totals, the first
   *  time it is needed. */
  ensureAttendance() {
    if (this.signedIn && this.miaState === "connected")
      untrack(() => void this.attendance.ensure({ allStats: true }));
  }

  loadAttendance() {
    return this.attendance.load({ allStats: true });
  }

  #attendanceById = $derived(
    new Map(
      (this.attendance.data?.all ?? []).map((item) => [item.id_kelas, item]),
    ),
  );
  incompleteAttendance = $derived(
    [...this.#attendanceById].some(([id, item]) => {
      const detail = this.#attendanceDetails.get(id);
      return "Err" in item.stats && (!detail?.stats || !!detail.error);
    }),
  );

  attendanceDetail(id: string): AttendanceDetail | undefined {
    if (this.demo)
      return { loading: false, error: "", stats: sampleAttendanceStats(id) };
    const bulk = this.#attendanceById.get(id)?.stats;
    if (bulk && "Ok" in bulk)
      return { loading: false, error: "", stats: bulk.Ok };
    return (
      this.#attendanceDetails.get(id) ??
      (bulk ? { loading: false, error: bulk.Err, stats: null } : undefined)
    );
  }

  #acceptAttendance(data: Attendance, previous: Attendance | null) {
    const previousTotals = new Map(
      previous?.all?.map((item) => [item.id_kelas, item.stats]),
    );
    const details = new Map(this.#attendanceDetails);
    this.#attendanceDetails.clear();
    for (const item of data.all ?? []) {
      if ("Ok" in item.stats) continue;
      const old = previousTotals.get(item.id_kelas);
      const stats =
        details.get(item.id_kelas)?.stats ??
        (old && "Ok" in old ? old.Ok : null);
      if (stats)
        this.#attendanceDetails.set(item.id_kelas, {
          loading: false,
          error: item.stats.Err,
          stats,
        });
    }
  }

  /** Each required course's distance from the attendance minimum. */
  attendanceRisks = $derived.by(() => {
    const out: { course: AttendanceCourse; risk: AttendanceRisk }[] = [];
    for (const course of this.attendanceCourses ?? []) {
      if (course.is_wajib_presensi === false) continue;
      const id = String(course.id_kelas);
      const stats = this.attendanceDetail(id)?.stats;
      if (!stats) continue;
      const planned = semesterMeetings(
        this.plannedMeetings(id),
        this.meetings(id)?.length,
      );
      out.push({
        course,
        risk: attendanceRisk(stats, attendanceMinimum, { planned }),
      });
    }
    return out;
  });
  attendanceSummary = $derived(
    attendanceSummary(
      this.attendanceRisks,
      locale.language,
      !this.incompleteAttendance,
    ),
  );

  async loadAttendanceDetail(id: string, force = false) {
    if (
      !this.signedIn ||
      this.miaState !== "connected" ||
      this.attendance.loading ||
      !this.attendance.data
    )
      return;
    const bulk = this.#attendanceById.get(id)?.stats;
    if (bulk && "Ok" in bulk) return;
    const existing = this.#attendanceDetails.get(id);
    if (existing?.loading || (existing && !force)) return;
    const pending = {
      loading: true,
      error: "",
      stats: existing?.stats ?? null,
    };
    this.#attendanceDetails.set(id, pending);
    const current = () =>
      this.signedIn &&
      this.miaState === "connected" &&
      this.#attendanceDetails.get(id) === pending;
    try {
      const data = await invoke<Attendance>("mia_get_attendance", {
        classId: id,
      });
      if (!current()) return;
      this.#attendanceDetails.set(id, {
        loading: false,
        error: "",
        stats: data.stats,
      });
    } catch (error) {
      if (!current()) return;
      this.#attendanceDetails.set(id, {
        loading: false,
        error: errorMessage(
          error,
          "Could not load attendance totals. Please try again.",
        ),
        stats: existing?.stats ?? null,
      });
    }
  }

  async refresh() {
    if (!this.canRefresh) return;
    this.now = Date.now();
    const loads: Promise<unknown>[] = [];
    const classroom = this.loadClassroom(true);
    if (classroom) loads.push(classroom);
    if (this.miaState === "connected") {
      loads.push(
        this.timetable.load(),
        this.academicProgress.load(),
        this.week.load(),
        this.record.load(),
        this.loadAttendance(),
      );
    }
    if (this.skemState === "connected" && this.skemRequired !== false)
      loads.push(this.skem.load());
    await Promise.all(loads);
  }

  /** Connects every failed service again. While the saved sign-in still waits
   *  for ITS's answer, that comes first and the services follow by themselves. */
  reconnect() {
    if (this.auth.offline) {
      void this.auth.action("auth_check_again");
      return;
    }
    // During another action, or while a service is still connecting, the
    // command does nothing, so that is not counted as a try.
    if (!this.auth.pending && !this.connecting)
      for (const { app, state } of this.auth.status.apps)
        if (state === "failed") this.#reconnectedAt.set(app, Date.now());
    void this.auth.action("auth_connect_apps");
  }

  openEvent(event: AgendaEvent) {
    this.selected = event;
    this.sheetOpen = true;
  }

  /**
   * Opens an ITS page. The desktop app hands it to the default browser; the
   * browser preview follows the link normally.
   */
  openExternal(event: MouseEvent | null, url: string) {
    if (!this.auth.native) {
      if (!event) window.open(url, "_blank", "noopener,noreferrer");
      return;
    }
    event?.preventDefault();
    openExternalUrl(url).catch(() =>
      toast.error(t("Could not open the link in your browser."), {
        description: t("Check that a default browser is set, then try again."),
      }),
    );
  }
}

const key = Symbol("workspace");

export function setWorkspace(workspace: Workspace) {
  setContext(key, workspace);
  return workspace;
}

export function getWorkspace(): Workspace {
  return getContext<Workspace>(key);
}
