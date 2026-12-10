import { getContext, setContext, untrack } from "svelte";
import { errorMessage } from "$lib/errors";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import { goto } from "$app/navigation";
import { invoke } from "@tauri-apps/api/core";
import { openExternalUrl } from "$lib/open-url";
import { toast } from "svelte-sonner";
import { AuthSession } from "$lib/auth.svelte";
import { locale } from "$lib/i18n/locale.svelte";
import { registerCourses } from "$lib/components/course/courses.svelte";
import { semesterClasses } from "./schedule/semester";
import { collectExams, sampleExams, upcomingExams } from "./schedule/exams";
import { skemRequiredFor } from "./record/record";
import { DashboardSource } from "./source.svelte";
import { CourseNames, sampleEnglishNames } from "./classroom/course-names";
import { courseOf, endTimestamp } from "./format";
import { android } from "$lib/platform";
import { notifications } from "./notify/notifications.svelte";
import { backgroundConfig, backgroundCourseNames } from "./notify/background";
import {
  DESKTOP_BACKGROUND_SYNC_INTERVAL_MS,
  shouldRunDesktopBackgroundSync,
} from "./background";
import { background } from "./background.svelte";
import { updates } from "$lib/updates/updates.svelte";
import {
  checkInNotices,
  dueNotices,
  materialIds,
  materialPollInterval,
  newMaterialNotices,
  plannedNotices,
} from "./notify/notify";
import {
  alreadyCheckedInError,
  friendlyCheckInError,
  hasRecordedAttendance,
  isLiveEvent,
  openForCheckIn,
  shouldPollLiveClass,
  type CheckInMode,
  type LiveClass,
} from "./presensi/checkin";
import type { ClassroomMaterials } from "./materials/materials";
import { stillOpen } from "./assignments/status";
import type { Position } from "./presensi/location";
import {
  attendanceMinimum,
  attendanceRisk,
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
type AttendanceDetail = {
  loading: boolean;
  error: string;
  stats: AttendanceStats | null;
};

/** How old classes and deadlines may be when the app comes back into view. */
const staleAfter = 30 * 60_000;

export class Workspace {
  auth = new AuthSession();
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
    },
  );
  materials = new DashboardSource<ClassroomMaterials>(
    "classroom_get_materials",
    "Classroom materials",
    {
      partialMessage: (data) =>
        data.complete ? "" : "Materials from some courses could not be loaded.",
    },
  );
  /** Enrolled Classroom courses, for "Go to class" on a class. */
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
  checkInOpen = $state(false);
  #classroomSources = [
    this.classroom,
    this.classroomSubmissions,
    this.announcements,
    this.materials,
    this.classroomFinished,
  ];
  #miaSources = [
    this.timetable,
    this.academicProgress,
    this.week,
    this.record,
    this.attendance,
  ];
  #sources = [
    ...this.#classroomSources,
    ...this.#miaSources,
    this.skem,
    this.classroomCourses,
  ];
  #classroomRun = $state.raw<Promise<void> | null>(null);
  #classroomRevision = 0;
  #wantAnnouncements = false;
  #wantMaterials = false;
  #snapshotUser: string | null = null;
  #snapshotTimer: ReturnType<typeof setTimeout> | null = null;
  #snapshotLastSaved = 0;

  mounted = $state(false);
  now = $state(Date.now());

  /* Overlays and chrome. */
  selected = $state<AgendaEvent | null>(null);
  sheetOpen = $state(false);
  commandOpen = $state(false);
  shortcutsOpen = $state(false);
  logoutOpen = $state(false);
  sidebarCollapsed = $state(false);
  /** Tablet widths always show the icon rail. */
  railOnly = $state(false);
  /** True between "G" and the key that completes a go-to shortcut. */
  keyLeader = $state(false);

  /* Schedule context survives moving between pages. */
  schedule = $state<{
    view: ScheduleView;
    date?: string;
    classes: boolean;
    deadlines: boolean;
  }>({ view: "timeline", classes: true, deadlines: true });

  demo = $derived(this.mounted && !this.auth.native);
  ready = $derived(
    this.demo ||
      this.auth.status.state === "signed_in" ||
      this.auth.status.state === "signing_out",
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
  teachingWeek = $derived(this.demo ? 12 : this.week.data);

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
   * What Android schedules reminders from. Its week ahead runs into next
   * week, so weekly classes come from this week and the next.
   */
  #reminderEvents = $derived.by(() =>
    this.demo || !this.courses
      ? this.events
      : [
          ...this.events.filter((event) => event.kind !== "class"),
          ...classEvents(this.courses, this.today, 2).map((event) =>
            this.eventName(event),
          ),
        ],
  );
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
   * Schedule's events: classes over the whole semester, earlier weeks from
   * Presensi and later weeks from the weekly timetable. Everything else
   * reads `events`, where the timetable sits on the current week only.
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
  currentClass = $derived(
    this.classes.find(
      (event) =>
        eventTimestamp(event) <= this.now && endTimestamp(event) > this.now,
    ),
  );
  /** The next class, looking past this week (so Saturday night and Sunday
   *  still find Monday's) through the semester-wide events. */
  nextClass = $derived(
    this.calendarEvents.find(
      (event) => event.kind === "class" && eventTimestamp(event) > this.now,
    ),
  );

  /** A class runs now, or starts or ended within 10 minutes. */
  aroundClass = $derived(
    this.calendarEvents.some((event) => {
      if (event.kind !== "class" || event.date !== this.today) return false;
      const margin = 10 * 60_000;
      return (
        eventTimestamp(event) - margin <= this.now &&
        this.now <= endTimestamp(event) + margin
      );
    }),
  );

  /** Presensi's live class; sample data uses the class running now. */
  live = $derived.by((): LiveClass | null => {
    if (!this.demo) {
      if (!this.aroundClass) return null;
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

  /** The timetable class matching Presensi's live class. */
  liveEvent = $derived.by(() => {
    const live = this.live;
    if (!live) return undefined;
    return this.calendarEvents.find(
      (event) =>
        event.date === this.today &&
        isLiveEvent(event, live) &&
        eventTimestamp(event) - 15 * 60_000 <= this.now &&
        this.now <= endTimestamp(event),
    );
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
      const message =
        typeof reason === "string" ? friendlyCheckInError(reason) : reason;
      if (typeof message === "string" && alreadyCheckedInError(message)) {
        this.#checkedInMeetings.add(meetingId);
        void this.liveClass.load();
        void this.loadAttendance();
      }
      throw message;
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

  /** Exams coming up in the next 14 days, surfaced on Today. */
  soonExams = $derived(upcomingExams(this.exams, this.today, 14));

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
  classesLoading = $derived(
    !this.demo &&
      !this.courses &&
      this.miaState !== "failed" &&
      !this.timetable.error,
  );
  deadlinesLoading = $derived(
    !this.demo &&
      !this.timeline &&
      this.classroomState !== "failed" &&
      !this.classroom.error,
  );
  /** Classroom's loaded window: the semester, as Moodle dates its courses. */
  firstDate = $derived(
    this.timeline
      ? jakartaToday(new Date(this.timeline.from * 1000))
      : this.demo
        ? undefined
        : addDays(this.today, -14),
  );
  lastDate = $derived(
    this.timeline
      ? jakartaToday(new Date(this.timeline.through * 1000))
      : this.demo
        ? undefined
        : addDays(this.today, 42),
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
  /** When the oldest data still on screen from a failed source was loaded. */
  staleSince = $derived.by(() => {
    const times = this.#failingSources
      .map((source) => source.updatedAt)
      .filter((time) => time !== null);
    return times.length ? Math.min(...times) : null;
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
        // Phones open the schedule as a list; wider screens as the timeline.
        if (matchMedia("(max-width: 47.99rem)").matches)
          this.schedule.view = "agenda";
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
      if (
        this.auth.native &&
        (this.auth.status.state === "signed_out" ||
          this.auth.status.state === "error")
      ) {
        if (this.auth.status.state === "signed_out") {
          untrack(() => notifications.clearAccountData());
        }
        void goto("/login", { replaceState: true });
      }
    });

    $effect(() => {
      if (!this.signedIn) {
        untrack(() => {
          this.#snapshotUser = null;
          if (this.#snapshotTimer) {
            clearTimeout(this.#snapshotTimer);
            this.#snapshotTimer = null;
          }
          this.#clearSources();
          this.sheetOpen = false;
          this.selected = null;
          updates.open = false;
          background.setupOpen = false;
          if (this.auth.native) this.commandOpen = false;
        });
      }
    });

    // Hydrate from the keychain-encrypted local snapshot for instant launch,
    // then refresh live in the background once services connect.
    $effect(() => {
      const user = this.auth.status.username;
      if (!this.auth.native || this.demo || !this.signedIn || !user) return;
      if (this.#snapshotUser === user) return;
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

    // Desktop reminders run off the 30-second clock, never on sample data.
    let notifyLoaded = false;
    $effect(() => {
      if (!this.auth.native || this.demo || !this.signedIn) return;
      if (!notifyLoaded) {
        notifyLoaded = true;
        untrack(() => {
          notifications.load();
          if (!android) void background.load();
        });
      }
      const { enabled, classes, deadlines, materials } = notifications.prefs;
      if (!enabled) return;
      const due = dueNotices(
        this.events,
        this.now,
        notifications.sent,
        {
          classes,
          deadlines,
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
        // Phones and desktop with background mode off pause polling while hidden.
        if (
          document.visibilityState === "hidden" &&
          (android || !background.runInBackground)
        ) {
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
      const age = () => Date.now() - (this.liveClass.updatedAt ?? 0);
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
    // and the reminders are planned from them: data older than half an hour
    // loads again. A glance within that time costs nothing.
    $effect(() => {
      if (this.demo || !this.signedIn) return;
      const old = (at: number | null) =>
        at !== null && Date.now() - at > staleAfter;
      const onReturn = () => {
        if (document.visibilityState !== "visible" || !this.canRefresh) return;
        if (old(this.classroom.updatedAt)) void this.loadClassroom(true);
        if (this.miaState === "connected" && old(this.timetable.updatedAt))
          void this.timetable.load();
      };
      document.addEventListener("visibilitychange", onReturn);
      return () => document.removeEventListener("visibilitychange", onReturn);
    });

    // Offer the first-run desktop background & autostart prompt once after sign-in.
    $effect(() => {
      if (android || !this.auth.native || this.demo || !this.signedIn) return;
      if (!background.loaded) return;
      untrack(() =>
        background.maybePromptSetup({
          native: this.auth.native,
          demo: this.demo,
          signedIn: this.signedIn,
        }),
      );
    });

    // Keep classes, deadlines, and materials fresh while MIA++ stays in the
    // desktop system tray so reminders and data stay current without opening it.
    $effect(() => {
      if (
        android ||
        !this.auth.native ||
        this.demo ||
        !this.signedIn ||
        !background.runInBackground
      )
        return;
      const sync = async () => {
        try {
          const online =
            typeof navigator === "undefined" || navigator.onLine !== false;
          const now = Date.now();
          const tasks: Promise<unknown>[] = [];
          if (
            this.classroomState === "connected" &&
            shouldRunDesktopBackgroundSync({
              online,
              canRefresh: this.canRefresh,
              lastUpdatedAt: this.classroom.updatedAt,
              now,
              intervalMs: DESKTOP_BACKGROUND_SYNC_INTERVAL_MS,
            })
          ) {
            const run = this.loadClassroom(true);
            if (run) tasks.push(run);
          }
          if (
            this.miaState === "connected" &&
            shouldRunDesktopBackgroundSync({
              online,
              canRefresh: this.canRefresh,
              lastUpdatedAt: this.timetable.updatedAt,
              now,
              intervalMs: DESKTOP_BACKGROUND_SYNC_INTERVAL_MS,
            })
          ) {
            tasks.push(this.timetable.load());
          }
          if (tasks.length) {
            await Promise.all(tasks);
          }
        } catch {
          // Sources track their own errors; retry on the next background cycle.
        }
      };
      const timer = setInterval(
        () => void sync(),
        DESKTOP_BACKGROUND_SYNC_INTERVAL_MS,
      );
      return () => clearInterval(timer);
    });

    // Android also schedules the week's reminders with the OS, so they
    // arrive while the app is closed. Settle data changes before replanning.
    $effect(() => {
      if (!android || !this.auth.native || this.demo) return;
      if (this.auth.status.state === "signed_out") {
        untrack(() => {
          void notifications.schedule([]);
          void notifications.configureBackground(null);
        });
        return;
      }
      if (!this.signedIn) return;
      const { enabled, classes, deadlines } = notifications.prefs;
      void notifications.prefs.background;
      const events = this.#reminderEvents;
      const language = locale.language;
      const timer = setTimeout(() => {
        const planned = enabled
          ? plannedNotices(events, Date.now(), { classes, deadlines }, language)
          : [];
        void notifications.schedule(planned);
        untrack(() => void this.#saveBackground());
      }, 2_000);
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
      registerCourses([
        ...this.events.map(courseOf),
        ...(this.demo
          ? sampleAttendance
          : (this.attendance.data?.courses ?? [])
        ).map((course) => course.nama_mk),
      ]);
    });
  }

  get signedIn() {
    return this.auth.status.state === "signed_in";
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
      const snapshot = await invoke<{
        savedAt: number;
        data: Record<string, unknown>;
      } | null>("snapshot_load");
      if (
        !snapshot?.data ||
        typeof snapshot.data !== "object" ||
        !this.signedIn ||
        this.auth.status.username !== user
      )
        return;
      const map = this.#snapshotMap();
      for (const [key, source] of Object.entries(map)) {
        const value = snapshot.data[key];
        if (value !== undefined && value !== null) {
          (source as DashboardSource<unknown>).hydrate(value, snapshot.savedAt);
        }
      }
    } catch {
      // Snapshot is purely an optimization; live fetches still run.
    }
  }

  #scheduleSnapshotSave(latestLive: number) {
    if (this.#snapshotTimer) clearTimeout(this.#snapshotTimer);
    this.#snapshotTimer = setTimeout(() => {
      this.#snapshotTimer = null;
      if (!this.signedIn || this.demo || !this.auth.native) return;
      const data: Record<string, unknown> = {};
      for (const [key, source] of Object.entries(this.#snapshotMap())) {
        if (source.data !== null) data[key] = source.data;
      }
      if (!Object.keys(data).length) return;
      this.#snapshotLastSaved = latestLive;
      void invoke("snapshot_save", { data }).catch(() => {});
    }, 1500);
  }

  #clearSources() {
    this.#classroomRevision++;
    this.#classroomRun = null;
    for (const source of this.#sources) source.clear();
    this.liveClass.clear();
    this.#checkedInMeetings.clear();
    this.checkInOpen = false;
    this.#attendanceDetails.clear();
    this.#wantAnnouncements = false;
    this.#wantMaterials = false;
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
    const courses = this.demo
      ? sampleAttendance
      : (this.attendance.data?.courses ?? []);
    const out: { course: AttendanceCourse; risk: AttendanceRisk }[] = [];
    for (const course of courses) {
      if (course.is_wajib_presensi === false) continue;
      const id = String(course.id_kelas);
      const stats = this.attendanceDetail(id)?.stats;
      if (!stats) continue;
      // The lecturers' plan, or at least the meetings already opened.
      const opened = this.meetings(id)?.length ?? 0;
      const plan = this.plannedMeetings(id);
      const planned = plan ? Math.max(plan, opened) : undefined;
      out.push({
        course,
        risk: attendanceRisk(stats, attendanceMinimum, { planned }),
      });
    }
    return out;
  });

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

  reconnect() {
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
      toast.error("Could not open the link in your browser.", {
        description: "Check that a default browser is set, then try again.",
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
