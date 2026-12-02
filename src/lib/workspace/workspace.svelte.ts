import { getContext, setContext, untrack } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import { goto } from "$app/navigation";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { toast } from "svelte-sonner";
import { AuthSession } from "$lib/auth.svelte";
import { registerCourses } from "$lib/components/course/courses.svelte";
import { DashboardSource } from "./source.svelte";
import { courseOf, endTimestamp } from "./format";
import { android } from "$lib/platform";
import { notifications } from "./notify/notifications.svelte";
import { dueNotices, plannedNotices } from "./notify/notify";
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
  jakartaToday,
  sampleAttendance,
  sampleAttendanceStats,
  sampleMeetings,
  type AgendaEvent,
  type Attendance,
  type AttendanceCourse,
  type AttendanceStats,
  type ClassroomAnnouncements,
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

/** The five places in the workspace, in navigation order. */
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
    icon: "clipboard-text",
    key: "A",
    description: "Classroom deadlines",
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
  #classroomSources = [
    this.classroom,
    this.classroomSubmissions,
    this.announcements,
    this.classroomFinished,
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
  connecting = $derived(
    this.auth.status.apps.some((app) => app.state === "checking"),
  );
  failedApps = $derived(
    this.auth.status.apps.filter((app) => app.state === "failed"),
  );

  timeline = $derived(this.classroom.data);
  courses = $derived(this.timetable.data);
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

  events = $derived.by(() =>
    this.demo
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
        ].sort((a, b) => eventTimestamp(a) - eventTimestamp(b)),
  );
  classes = $derived(this.events.filter((event) => event.kind === "class"));
  deadlines = $derived(
    this.events.filter((event) => event.kind === "deadline"),
  );
  currentClass = $derived(
    this.classes.find(
      (event) =>
        eventTimestamp(event) <= this.now && endTimestamp(event) > this.now,
    ),
  );
  nextClass = $derived(
    this.classes.find((event) => eventTimestamp(event) > this.now),
  );
  upcomingDeadlines = $derived(
    this.deadlines.filter((event) => eventTimestamp(event) >= this.now),
  );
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
  /** Classroom's loaded window: the past 14 days and the next 6 weeks. */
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
        // Phones open the schedule as a list; wider screens as the timeline.
        if (matchMedia("(max-width: 47.99rem)").matches)
          this.schedule.view = "agenda";
        try {
          this.sidebarCollapsed =
            localStorage.getItem("mia-sidebar") === "collapsed";
        } catch {
          // Keep the default layout.
        }
        const timer = setInterval(() => (this.now = Date.now()), 30_000);
        return () => {
          this.#clearSources();
          stop();
          clearInterval(timer);
        };
      }),
    );

    $effect(() => {
      if (
        this.auth.native &&
        (this.auth.status.state === "signed_out" ||
          this.auth.status.state === "error")
      )
        void goto("/login", { replaceState: true });
    });

    $effect(() => {
      if (!this.signedIn) {
        untrack(() => {
          this.#clearSources();
          this.sheetOpen = false;
          this.selected = null;
          if (this.auth.native) this.commandOpen = false;
        });
      }
    });

    // Start the agenda reads before page effects ask for supporting data.
    $effect.pre(() => {
      if (!this.signedIn) return;
      if (this.classroomState === "connected")
        untrack(() => void this.loadClassroom());
      else untrack(() => this.#invalidateClassroom());
    });
    $effect.pre(() => {
      if (!this.signedIn) return;
      if (this.miaState === "connected")
        untrack(() => void this.timetable.ensure());
      else
        untrack(() => {
          for (const source of this.#miaSources) source.invalidate();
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
        untrack(() => notifications.load());
      }
      const { enabled, classes, deadlines } = notifications.prefs;
      if (!enabled) return;
      const due = dueNotices(this.events, this.now, notifications.sent, {
        classes,
        deadlines,
      });
      untrack(() => void notifications.deliver(due));
    });

    // Android also schedules the week's reminders with the OS, so they
    // arrive while the app is closed. Settle data changes before replanning.
    $effect(() => {
      if (!android || !this.auth.native || this.demo) return;
      if (this.auth.status.state === "signed_out") {
        untrack(() => void notifications.schedule([]));
        return;
      }
      if (!this.signedIn) return;
      const { enabled, classes, deadlines } = notifications.prefs;
      const events = this.events;
      const timer = setTimeout(() => {
        const planned = enabled
          ? plannedNotices(events, Date.now(), { classes, deadlines })
          : [];
        void notifications.schedule(planned);
      }, 2_000);
      return () => clearTimeout(timer);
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

  #clearSources() {
    this.#classroomRevision++;
    this.#classroomRun = null;
    for (const source of this.#sources) source.clear();
    this.#attendanceDetails.clear();
    this.#wantAnnouncements = false;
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
    if (this.signedIn && this.skemState === "connected")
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
      if (timeline) await this.#loadSubmissions(timeline);
      if (!current()) return;
      const announcements = force || this.#wantAnnouncements;
      if (announcements) await this.announcements.load();
      if (!current()) return;
      if (timeline) await this.#loadFinished(timeline);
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
      .filter((item) => item.kind === "assign")
      .map(({ id, url }) => ({ id, url }));
    return this.classroomSubmissions.load({ known });
  }

  #loadFinished(timeline: ClassroomTimeline) {
    return this.classroomFinished.load({
      known: timeline.deadlines.map((item) => item.id),
    });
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
        error:
          typeof error === "string"
            ? error
            : "Could not load attendance totals. Please try again.",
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
    if (this.skemState === "connected") loads.push(this.skem.load());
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
    openUrl(url).catch(() =>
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
