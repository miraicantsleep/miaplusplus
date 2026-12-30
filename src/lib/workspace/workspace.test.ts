import {
  afterEach,
  beforeAll,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from "vitest";
import { emit } from "@tauri-apps/api/event";
import { courseHues } from "../components/course/palette";
import type { ClassroomDeadline, MiaCourse, Submission } from "./data";
import { noticeId } from "./notify/notify";
import { compileStore, launch, startClock, stopClock } from "./testing/launch";

const minute = 60_000;
const hour = 60 * minute;
const day = 24 * hour;
/** A Monday morning. */
const now = Date.parse("2026-12-07T08:00:00+07:00");
/** Saved settings with every reminder and alert turned off. */
const off = JSON.stringify({ enabled: false });
/** The answer of a command that fails with this sentence. */
const down = (message: string) => () => {
  throw message;
};

let script: string;
beforeAll(async () => {
  script = await compileStore();
});
beforeEach(() => startClock(now));
afterEach(stopClock);

type Options = Parameters<typeof launch>[2];

/** The app as a signed-in student has it open. */
async function openApp(options?: Options) {
  const { opened, ...app } = await launch(
    script,
    ({ Workspace }) => {
      const ws = new Workspace();
      ws.start();
      return ws;
    },
    options,
  );
  return { ...app, ws: opened };
}

function work(
  id: number,
  due: number,
  submission: Submission = "not_submitted",
  course = "Algoritma",
): ClassroomDeadline {
  return {
    id,
    title: `Work ${id}`,
    course,
    dueAt: due / 1000,
    url: `https://classroom.its.ac.id/mod/assign/view.php?id=${id}`,
    kind: "assign",
    submission,
  };
}

const timeline = (...deadlines: ClassroomDeadline[]) => ({
  deadlines,
  from: now / 1000 - 90 * 86_400,
  through: now / 1000 + 90 * 86_400,
  refreshedAt: now / 1000,
});

/** A class every Monday at 08:20. */
const lesson = (nama_mk: string): MiaCourse => ({
  nama_mk,
  kode_mk: nama_mk.slice(0, 3),
  kelas: "A",
  jadwal_khusus: [],
  jadwal_berulang: [
    {
      nama_hari_en: "Monday",
      nama_hari: "Senin",
      tanggal: null,
      jam_mulai: "08:20",
      jam_selesai: "10:00",
      kode_ruang: "TW1-101",
    },
  ],
});

describe("coming back to the app", () => {
  it("reads classes and deadlines again, once, after half an hour", async () => {
    const app = await openApp();
    await app.away(45 * minute);
    // Not forced, which would read every submitted assignment again too.
    expect(app.calls("classroom_get_timeline")).toEqual([{ force: false }]);
    expect(app.calls("mia_get_schedule")).toHaveLength(1);
    expect(app.calls("classroom_get_submissions")).toHaveLength(1);
  });

  it("reads nothing after a short time away", async () => {
    const app = await openApp();
    await app.away(20 * minute);
    expect(app.reads()).toEqual([]);
  });

  it("notices a window opened from the tray, which only gets focus", async () => {
    const app = await openApp({ saved: { "mia-notifications": off } });
    await app.wait(45 * minute);
    app.forget();
    await app.focus();
    expect(app.calls("classroom_get_timeline")).toEqual([{ force: false }]);
    expect(app.calls("mia_get_schedule")).toHaveLength(1);
  });

  it("asks a service that is down once a minute at most", async () => {
    const app = await openApp();
    app.replies.mia_get_schedule = down("MIA is unavailable.");
    await app.away(45 * minute);
    await app.focus();
    expect(app.calls("mia_get_schedule")).toHaveLength(1);
    await app.away(2 * minute);
    expect(app.calls("mia_get_schedule")).toHaveLength(2);
  });

  it("gives materials the same break, and keeps watching them", async () => {
    const app = await openApp({
      answers: { classroom_get_materials: down("Classroom is unavailable.") },
    });
    const tries = () => app.calls("classroom_get_materials").length;
    await app.away(2 * minute);
    expect(tries()).toBe(1);
    await app.away(10_000);
    await app.away(10_000);
    expect(tries()).toBe(1);
    await app.wait(30 * minute);
    expect(tries()).toBe(2);
  });

  it("reads the week again when old, and attendance on a new day", async () => {
    const app = await openApp();
    app.ws.ensureTeachingWeek();
    app.ws.ensureAttendance();
    await app.wait();
    app.forget();

    await app.away(45 * minute);
    expect(app.calls("mia_get_teaching_week")).toHaveLength(1);
    expect(app.calls("mia_get_attendance")).toEqual([]);

    app.forget();
    await app.away(day);
    expect(app.calls("mia_get_teaching_week")).toHaveLength(1);
    expect(app.calls("mia_get_attendance")).toEqual([{ allStats: true }]);
  });

  it("reads materials again once they have been opened", async () => {
    const materials = { courses: [], complete: true };
    const app = await openApp({
      answers: { snapshot_load: { savedAt: now - day, data: { materials } } },
      saved: { "mia-notifications": off },
    });
    await app.away(45 * minute);
    expect(app.calls("classroom_get_materials")).toEqual([]);
    app.ws.ensureMaterials();
    await app.wait();
    app.forget();
    await app.away(45 * minute);
    expect(app.calls("classroom_get_materials")).toHaveLength(1);
  });

  it("stops when the pages close", async () => {
    const app = await openApp();
    app.close();
    expect(vi.getTimerCount()).toBe(0);
    await app.away(day);
    expect(app.reads()).toEqual([]);
  });
});

describe("a service changing state", () => {
  it("leaves Classroom alone when it was another service", async () => {
    const app = await openApp({ services: { kemahasiswaan: "checking" } });
    await app.report({ kemahasiswaan: "connected" });
    expect(app.reads()).toEqual([]);
  });

  it("reads Classroom again when it was Classroom", async () => {
    const app = await openApp({ services: { classroom: "checking" } });
    expect(app.ws.classroom.requested).toBe(false);
    await app.report({ classroom: "connected" });
    expect(app.calls("classroom_get_timeline")).toHaveLength(1);
  });
});

describe("a desktop window left in the tray", () => {
  it("reads classes and deadlines again every hour", async () => {
    const app = await openApp();
    await app.wait(55 * minute);
    expect(app.calls("classroom_get_timeline")).toEqual([]);
    await app.wait(20 * minute);
    expect(app.calls("classroom_get_timeline")).toEqual([{ force: false }]);
    expect(app.calls("mia_get_schedule")).toHaveLength(1);
    await app.wait(3 * hour);
    expect(app.calls("classroom_get_timeline")).toHaveLength(3);
  });

  it("waits for a connection", async () => {
    const app = await openApp();
    app.device.onLine = false;
    await app.wait(2 * hour);
    expect(app.reads()).toEqual([]);
    app.device.onLine = true;
    await app.wait(10 * minute);
    expect(app.calls("mia_get_schedule")).toHaveLength(1);
  });

  it("leaves a phone to its background check", async () => {
    const app = await openApp({ android: true });
    await app.wait(3 * hour);
    expect(app.calls("classroom_get_timeline")).toEqual([]);
    expect(app.calls("mia_get_schedule")).toEqual([]);
  });
});

describe("a phone out of view during class", () => {
  it("asks MIA every five minutes, whether or not it answers", async () => {
    const app = await openApp({
      android: true,
      answers: {
        mia_get_schedule: [lesson("Algoritma")],
        mia_get_live_class: down("MIA is unavailable."),
      },
    });
    const asked = () => app.calls("mia_get_live_class").length;
    // Asking starts ten minutes before the class.
    await app.wait(11 * minute);
    app.forget();
    Object.assign(document, { visibilityState: "hidden" });
    await app.wait(20 * minute);
    expect(asked()).toBe(4);
    await app.away(minute);
    await app.away(5_000);
    expect(asked()).toBe(5);
  });
});

describe("data from the last session", () => {
  const yesterday = now - 15 * hour;

  it("takes in what an incomplete answer brings and keeps the rest", async () => {
    const app = await openApp({
      services: { classroom: "checking" },
      answers: {
        snapshot_load: {
          savedAt: yesterday,
          data: {
            classroom: timeline(work(1, now + day), work(2, now + day)),
            classroomSubmissions: {
              statuses: [
                { id: 1, submission: "not_submitted" },
                { id: 2, submission: "submitted" },
              ],
              undated: [],
              complete: true,
            },
          },
        },
        classroom_get_timeline: timeline(
          work(1, now + day),
          work(2, now + day),
        ),
        classroom_get_submissions: {
          statuses: [{ id: 1, submission: "submitted" }],
          undated: [],
          complete: false,
        },
      },
    });
    const statuses = () => app.ws.deadlines.map((event) => event.submission);
    expect(statuses()).toEqual(["not_submitted", "submitted"]);

    await app.report({ classroom: "connected" });
    expect(statuses()).toEqual(["submitted", "submitted"]);
    expect(app.ws.classroomSubmissions).toMatchObject({
      error:
        "Some submission statuses or undated assignments could not be loaded.",
      updatedAt: yesterday,
    });
  });

  it("keeps older statuses while Classroom is still reading them", async () => {
    const done = work(1, now - 30 * day, "submitted");
    const unread = { ...done, submission: "unknown" };
    const app = await openApp({
      services: { classroom: "checking" },
      answers: {
        snapshot_load: {
          savedAt: yesterday,
          data: { classroomFinished: { finished: [done], complete: true } },
        },
        classroom_get_finished: ({ older }: { older?: boolean }) =>
          older
            ? { finished: [unread], complete: false }
            : { finished: [unread], complete: true, olderPending: true },
      },
    });
    await app.report({ classroom: "connected" });
    expect(app.calls("classroom_get_finished")).toHaveLength(2);
    expect(app.ws.classroomFinished.data?.finished).toEqual([done]);
    expect(app.ws.classroomFinished.updatedAt).toBe(yesterday);
  });

  it("shows a new material from an incomplete answer, without alerts", async () => {
    const materials = (complete: boolean, ...ids: number[]) => ({
      complete,
      courses: [
        {
          id: 1,
          name: "Algoritma",
          url: "",
          dated: true,
          sections: [
            {
              title: "Week 1",
              url: null,
              materials: ids.map((id) => ({
                id,
                name: `File ${id}`,
                kind: "file",
                url: "",
                fileType: null,
                updatedAt: null,
              })),
            },
          ],
        },
      ],
    });
    const app = await openApp({
      services: { classroom: "checking" },
      answers: {
        snapshot_load: {
          savedAt: yesterday,
          data: { materials: materials(true, 10, 12) },
        },
        classroom_get_materials: materials(false, 10),
      },
      saved: { "mia-seen-materials": '{"student":[10]}' },
    });
    await app.report({ classroom: "connected" });
    // Nothing in it is new, so the fuller list stays.
    expect(app.ws.courseMaterials).toEqual(materials(true, 10, 12));
    app.replies.classroom_get_materials = materials(false, 10, 11);
    await app.ws.materials.load();
    expect(app.ws.courseMaterials).toEqual(materials(false, 10, 11));
    expect(app.ws.materials.updatedAt).toBeNull();
    expect(app.notified).toEqual([]);
    expect(localStorage.getItem("mia-seen-materials")).toBe('{"student":[10]}');
  });

  it("never takes an incomplete answer without posts for none", async () => {
    const answer = (complete: boolean) => ({
      posts: [],
      coursesChecked: 1,
      complete,
    });
    const app = await openApp({
      answers: { classroom_get_announcements: answer(false) },
    });
    await app.ws.announcements.load();
    expect(app.ws.posts).toBeNull();
    expect(app.ws.announcements.error).not.toBe("");
    app.replies.classroom_get_announcements = answer(true);
    const again = app.ws.announcements.load();
    expect(app.ws.announcementsLoading).toBe(true);
    await again;
    expect(app.ws.posts).toEqual([]);
  });

  it("keeps the time each part was read when it is saved again", async () => {
    const lastWeek = now - 7 * day;
    const app = await openApp({
      services: { classroom: "checking" },
      answers: {
        snapshot_load: {
          savedAt: yesterday,
          data: {
            timetable: [lesson("Algoritma")],
            classroom: timeline(),
            "@readAt": { timetable: lastWeek },
          },
        },
        mia_get_schedule: down("MIA is unavailable."),
      },
    });
    expect(app.ws.timetable.updatedAt).toBe(lastWeek);
    // Saved by a version that kept no time for it.
    expect(app.ws.classroom.updatedAt).toBe(yesterday);

    await app.report({ classroom: "connected" });
    await app.wait(2_000);
    const [{ data }] = app.calls("snapshot_save") as [
      { data: Record<string, unknown> },
    ];
    expect(data.timetable).toEqual([lesson("Algoritma")]);
    expect(data["@readAt"]).toMatchObject({
      timetable: lastWeek,
      classroom: now,
    });
  });

  describe("reminders", () => {
    const answers = {
      snapshot_load: {
        savedAt: yesterday,
        data: {
          timetable: [lesson("Algoritma")],
          classroom: timeline(work(1, now + 50 * minute)),
          classroomSubmissions: { statuses: [], undated: [], complete: true },
          classroomFinished: { finished: [], complete: true },
        },
      },
    };
    const services = { mia: "checking", classroom: "checking" } as const;

    it("wait for Classroom's answer when it is about a deadline", async () => {
      const app = await openApp({ answers, services });
      expect(app.notified).toEqual(["Algoritma (A) starts at 08:20"]);
      // It was handed in elsewhere, so Classroom no longer lists it.
      await app.report({ classroom: "connected" });
      await app.wait(2 * minute);
      expect(app.notified).toHaveLength(1);
    });

    it("use the last session's deadlines when Classroom cannot answer", async () => {
      const failed = await openApp({ answers, services });
      await failed.report({ classroom: "failed" });
      expect(failed.notified).toContain("Assignment due in 50 min");

      const silent = await openApp({
        answers: {
          ...answers,
          classroom_get_timeline: down("Classroom is unavailable."),
        },
        services,
      });
      await silent.report({ classroom: "connected" });
      expect(silent.notified).toContain("Assignment due in 50 min");
    });
  });
});

describe("opening while ITS cannot be reached", () => {
  const yesterday = now - 15 * hour;
  const live = {
    mia: "connected",
    classroom: "connected",
    kemahasiswaan: "connected",
  } as const;
  const checking = {
    mia: "checking",
    classroom: "checking",
    kemahasiswaan: "checking",
  } as const;
  const snapshot_load = {
    savedAt: yesterday,
    data: {
      timetable: [lesson("Algoritma")],
      classroom: timeline(work(1, now + 50 * minute)),
    },
  };
  const openOffline = (options?: Options) =>
    openApp({
      offline: true,
      ...options,
      answers: { snapshot_load, ...options?.answers },
    });

  it("shows what was saved last and asks ITS for nothing", async () => {
    const app = await openOffline();
    expect(app.ws.ready).toBe(true);
    expect(app.ws.classes.map(({ title }) => title)).toEqual(["Algoritma (A)"]);
    expect(app.ws.upcomingDeadlines.map(({ title }) => title)).toEqual([
      "Work 1",
    ]);
    expect(app.ws.classroom.updatedAt).toBe(yesterday);
    app.ws.ensureMaterials();
    app.ws.ensureAttendance();
    app.ws.ensureAcademicRecord();
    await app.ws.refresh();
    await app.away(2 * hour);
    await app.wait(2 * hour);
    expect(app.reads()).toEqual([]);
    expect(app.calls("snapshot_save")).toEqual([]);
    expect(app.visited).toEqual([]);
    // What was never loaded is not on its way either.
    expect(app.ws.materialsLoading).toBe(false);
  });

  it("opens no page before the saved data is in", async () => {
    const app = await openOffline({
      answers: {
        snapshot_load: () =>
          new Promise((answer) => setTimeout(() => answer(snapshot_load), 500)),
      },
    });
    expect(app.ws.ready).toBe(false);
    await app.wait(500);
    expect(app.ws.ready).toBe(true);
    expect(app.ws.classes).toHaveLength(1);
  });

  it("reminds of classes and deadlines from it", async () => {
    const app = await openOffline();
    expect(app.notified).toEqual([
      "Algoritma (A) starts at 08:20",
      "Assignment due in 50 min",
    ]);
  });

  it("goes on with live data once ITS answers", async () => {
    const app = await openOffline();
    app.ws.shortcutsOpen = true;
    await app.report(checking, "signed_in");
    // Nothing on screen goes away meanwhile.
    expect(app.ws.ready && app.ws.shortcutsOpen).toBe(true);
    expect(app.ws.classes).toHaveLength(1);
    await app.report(live);
    expect(app.calls("mia_get_schedule")).toHaveLength(1);
    expect(app.calls("classroom_get_timeline")).toHaveLength(1);
    expect(app.calls("snapshot_load")).toEqual([]);
    expect(app.ws.timetable.cached).toBe(false);
  });

  it("asks about the sign-in again instead of the services", async () => {
    const app = await openOffline();
    app.ws.reconnect();
    await app.wait();
    expect(app.calls("auth_check_again")).toHaveLength(1);
    expect(app.calls("auth_connect_apps")).toEqual([]);
    expect(app.ws.ready && app.ws.classes.length).toBe(1);
  });

  it("asks again now and then, also while the student looks", async () => {
    const app = await openOffline();
    app.replies.auth_check_again = down("Check your connection.");
    document.hasFocus = () => true;
    await app.wait(21 * minute);
    expect(app.calls("auth_check_again")).toHaveLength(2);
  });

  it("leads to the sign-in page when the sign-in has ended", async () => {
    const app = await openOffline();
    await app.report({}, "signed_out", true);
    expect(app.visited).toEqual(["/login"]);
    expect(app.ws.ready).toBe(false);
    expect(app.ws.classes).toEqual([]);
  });

  it("leads there when nothing was saved to show", async () => {
    const app = await openOffline({
      answers: {
        auth_get_status: {
          state: "error",
          unchecked: true,
          revision: 1,
          apps: [],
        },
      },
    });
    expect(app.visited).toEqual(["/login"]);
    expect(app.calls("snapshot_load")).toEqual([]);
  });

  it("shows nobody what was saved for somebody else", async () => {
    const app = await openOffline();
    app.replies.snapshot_load = null;
    await emit("auth:changed", {
      state: "signed_in",
      revision: 100,
      username: "another-student",
      apps: [{ app: "mia", state: "checking" }],
    });
    await app.wait();
    expect(app.calls("snapshot_load")).toHaveLength(1);
    expect(app.ws.classes).toEqual([]);
    expect(app.ws.deadlines).toEqual([]);
  });

  it("leaves the reminders Android has planned", async () => {
    const app = await openOffline({ android: true });
    await app.wait(5_000);
    expect(app.calls("android_background_configure")).toEqual([]);
    expect(app.calls("plugin:notification|cancel")).toEqual([]);
  });
});

describe("reminders planned with Android", () => {
  const due = now + 3 * day;
  /** The ids Android knows a piece of work's two reminders by. */
  const idsOf = (work: number) =>
    [hour, day].map((lead) => noticeId(`classroom-${work}@${due}#${lead}`));
  const ids = idsOf(1);
  const planned = [...ids, 7].map((id) => ({ id }));
  const answers = {
    classroom_get_timeline: timeline(work(1, due)),
    "plugin:notification|get_pending": planned,
  };

  it("stay until both classes and deadlines are known", async () => {
    const app = await openApp({
      android: true,
      answers: { ...answers, mia_get_schedule: down("MIA is unavailable.") },
    });
    await app.wait(5_000);
    expect(app.ws.deadlinesReady).toBe(true);
    expect(app.calls("plugin:notification|cancel")).toEqual([]);
    expect(app.calls("plugin:notification|batch")).toEqual([]);

    app.replies.mia_get_schedule = [];
    await app.ws.timetable.load();
    await app.wait(5_000);
    expect(app.calls("plugin:notification|cancel")).toEqual([
      { notifications: [7] },
    ]);
    // All of them, listed or not: the list outlives alarms that a force stop
    // cleared, and the first plan of a session sets those again.
    const [{ notifications }] = app.calls("plugin:notification|batch") as [
      { notifications: { id: number }[] },
    ];
    expect(notifications.map((item) => item.id).sort()).toEqual(ids.sort());
  });

  describe("by a background check", () => {
    // It knew that work 1 was handed in, and found work 3.
    const held = [...idsOf(2), ...idsOf(3)].map((id) => ({ id }));
    const sent = [1, 2, 3].flatMap((work) =>
      [hour, day].map((lead) => [`classroom-${work}@${due}#${lead}`, due]),
    );
    const lastSession = {
      android: true,
      services: { mia: "checking", classroom: "checking" },
      answers: {
        snapshot_load: {
          savedAt: now - 15 * hour,
          data: {
            timetable: [],
            classroom: timeline(work(1, due), work(2, due), work(4, due)),
          },
        },
        classroom_get_timeline: timeline(work(2, due), work(4, due)),
        "plugin:notification|get_pending": held,
      },
      saved: { "mia-notified": JSON.stringify(Object.fromEntries(sent)) },
    } as const;
    const of = (...works: number[]) => works.flatMap(idsOf).sort();
    /** What was asked of Android since the last `forget`. */
    const changes = (app: Awaited<ReturnType<typeof openApp>>) => {
      const items = <T>(command: string) =>
        app
          .calls(`plugin:notification|${command}`)
          .flatMap((args) => args.notifications as T[]);
      return {
        cancelled: items<number>("cancel").sort(),
        armed: items<{ id: number }>("batch")
          .map(({ id }) => id)
          .sort(),
      };
    };

    it("stay until newer data than the last session's is in", async () => {
      const app = await openApp(lastSession);
      await app.wait(5_000);
      // Android never had work 4, so no check can have dropped it.
      expect(changes(app)).toEqual({ cancelled: [], armed: of(2, 4) });
      app.forget();
      await app.report({ mia: "connected", classroom: "connected" });
      await app.wait(5_000);
      expect(changes(app)).toEqual({ cancelled: of(3), armed: of(2, 4) });
    });

    it("stay while an app that was left open reads again", async () => {
      const app = await openApp({
        android: true,
        answers: {
          classroom_get_timeline: timeline(work(1, due), work(2, due)),
        },
      });
      await app.wait(5_000);
      expect(changes(app)).toEqual({ cancelled: [], armed: of(1, 2) });
      app.forget();
      app.replies["plugin:notification|get_pending"] = held;
      app.replies.classroom_get_timeline = () =>
        new Promise((answer) =>
          setTimeout(answer, 8_000, timeline(work(2, due), work(4, due))),
        );
      await app.away(day);
      await app.wait(5_000);
      expect(changes(app)).toEqual({ cancelled: [], armed: [] });
      await app.wait(10_000);
      expect(changes(app)).toEqual({ cancelled: of(3), armed: of(4) });
    });

    it("give way to the last session's when no newer data comes", async () => {
      const app = await openApp(lastSession);
      await app.report({ mia: "failed", classroom: "failed" });
      await app.wait(5_000);
      expect(changes(app)).toEqual({ cancelled: of(3), armed: of(1, 2, 4) });
    });
  });

  it("are cancelled when reminders are off, whatever is known", async () => {
    const app = await openApp({
      android: true,
      answers: { ...answers, mia_get_schedule: down("MIA is unavailable.") },
      saved: { "mia-notifications": off },
    });
    await app.wait(5_000);
    expect(app.calls("plugin:notification|cancel")).toEqual([
      { notifications: planned.map(({ id }) => id) },
    ]);
  });

  it("are cancelled when the student signs out", async () => {
    const app = await openApp({ android: true, answers });
    app.forget();
    await app.report({}, "signed_out");
    expect(app.calls("plugin:notification|cancel")).toEqual([
      { notifications: planned.map(({ id }) => id) },
    ]);
  });

  it("stay when the sign-in ran out by itself", async () => {
    const sent = JSON.stringify({ "deadline:1": now });
    const seen = JSON.stringify({ student: [1, 2] });
    const run = async (android: boolean) => {
      const app = await openApp({
        android,
        answers,
        saved: { "mia-notified": sent, "mia-seen-materials": seen },
      });
      app.forget();
      await app.report({}, "signed_out", true);
      expect(localStorage.getItem("mia-notified")).toContain("deadline:1");
      expect(localStorage.getItem("mia-seen-materials")).toBe(seen);
      return app;
    };
    const phone = await run(true);
    expect(phone.calls("plugin:notification|cancel")).toEqual([]);
    expect(phone.calls("android_background_configure")).toEqual([]);
    expect(phone.notified).toEqual([]);
    // A desktop has nothing armed, so it says that they stop.
    const desktop = await run(false);
    expect(desktop.notified).toEqual(["Sign in to MIA++ again"]);
  });

  it("are cancelled when the saved sign-in is cleared", async () => {
    const forget = async (android: boolean) => {
      const app = await launch(
        script,
        ({ AuthSession }) => {
          const auth = new AuthSession();
          auth.mount();
          return auth;
        },
        {
          android,
          answers: {
            ...answers,
            auth_get_status: { state: "error", revision: 1, apps: [] },
            auth_forget_session: { state: "signed_out", revision: 2, apps: [] },
          },
        },
      );
      await app.opened.action("auth_forget_session");
      await app.wait();
      expect(app.opened.status.state).toBe("signed_out");
      return app;
    };
    const phone = await forget(true);
    expect(phone.calls("plugin:notification|cancel")).toEqual([
      { notifications: planned.map(({ id }) => id) },
    ]);
    expect(phone.calls("android_background_configure")).toEqual([
      { config: null, enabled: false },
    ]);
    const desktop = await forget(false);
    expect(desktop.calls("plugin:notification|get_pending")).toEqual([]);
    expect(desktop.calls("android_background_configure")).toEqual([]);
  });
});

describe("a service whose session ended", () => {
  it("connects again by itself, once in ten minutes", async () => {
    const app = await openApp();
    const tries = () => app.calls("auth_connect_apps").length;
    await app.report({ mia: "failed" });
    expect(tries()).toBe(1);
    await app.report({ mia: "failed" });
    expect(tries()).toBe(1);
    await app.away(5 * minute);
    expect(tries()).toBe(1);
    await app.away(6 * minute);
    expect(tries()).toBe(2);
  });

  it("is tried again while the app waits in the tray", async () => {
    const app = await openApp();
    await app.report({ classroom: "failed" });
    await app.report({ classroom: "failed" });
    app.forget();
    await app.wait(15 * minute);
    expect(app.calls("auth_connect_apps")).toHaveLength(1);
  });

  it("waits for the student when it never connected", async () => {
    const app = await openApp({ services: { mia: "checking" } });
    await app.report({ mia: "failed" });
    await app.away(day);
    expect(app.calls("auth_connect_apps")).toEqual([]);
    // Once it did connect, its session ending is another matter.
    app.ws.reconnect();
    await app.report({ mia: "connected" });
    await app.wait(hour);
    app.forget();
    await app.report({ mia: "failed" });
    expect(app.calls("auth_connect_apps")).toHaveLength(1);
  });

  it("is tried again out of sight, also when it never connected", async () => {
    const app = await openApp({ services: { mia: "checking" } });
    await app.report({ mia: "failed" });
    await app.wait(11 * minute);
    expect(app.calls("auth_connect_apps")).toHaveLength(1);
    await app.report({ mia: "failed" });
    await app.wait(10 * minute);
    expect(app.calls("auth_connect_apps")).toHaveLength(2);
    // With the window in front that is up to the student.
    await app.report({ mia: "failed" });
    document.hasFocus = () => true;
    await app.wait(hour);
    expect(app.calls("auth_connect_apps")).toHaveLength(2);
  });

  it("is tried again out of sight when it had failed before the page opened", async () => {
    const app = await openApp({ services: { mia: "failed" } });
    await app.wait(11 * minute);
    expect(app.calls("auth_connect_apps")).toHaveLength(1);
  });

  it("counts the student's own try", async () => {
    const app = await openApp();
    await app.report({ mia: "failed" });
    await app.report({ mia: "failed" });
    await app.wait(9 * minute);
    app.forget();
    app.ws.reconnect();
    await app.report({ mia: "failed" });
    await app.away(5 * minute);
    expect(app.calls("auth_connect_apps")).toHaveLength(1);
  });

  it("does not count a try while another service is connecting", async () => {
    const app = await openApp({ services: { classroom: "checking" } });
    await app.report({ mia: "failed" });
    // Rust ignores this one, so MIA still has its own to come.
    app.ws.reconnect();
    await app.wait();
    app.forget();
    await app.report({ classroom: "connected" });
    expect(app.calls("auth_connect_apps")).toHaveLength(1);
  });

  it("stays disconnected after a sign-out that did not finish", async () => {
    const app = await openApp();
    await app.report({}, "signing_out");
    // Rust goes back to signed in and drops every service.
    await app.report(
      { mia: "failed", classroom: "failed", kemahasiswaan: "failed" },
      "signed_in",
    );
    await app.away(day);
    await app.wait(hour);
    expect(app.calls("auth_connect_apps")).toEqual([]);
  });

  it("waits until the device is online", async () => {
    const app = await openApp();
    app.device.onLine = false;
    await app.report({ classroom: "failed" });
    expect(app.calls("auth_connect_apps")).toEqual([]);
    app.device.onLine = true;
    await app.away(minute);
    expect(app.calls("auth_connect_apps")).toHaveLength(1);
  });
});

describe("a saved sign-in that ITS could not be asked about", () => {
  const minutes = (count: number) => count * minute;
  const start = (status: object, saved = {}) =>
    launch(
      script,
      ({ AuthSession }) => {
        const auth = new AuthSession();
        auth.mount();
        return auth;
      },
      {
        answers: {
          auth_get_status: { revision: 0, apps: [], ...status },
          auth_check_again: { state: "checking", revision: 1, apps: [] },
        },
        saved,
      },
    );

  it("is checked again once the device is online", async () => {
    const app = await start({ state: "error", unchecked: true });
    window.dispatchEvent(new Event("online"));
    await app.wait();
    expect(app.calls("auth_check_again")).toHaveLength(1);
    // That check is still running.
    window.dispatchEvent(new Event("online"));
    await app.wait(minutes(20));
    expect(app.calls("auth_check_again")).toHaveLength(1);
  });

  it("is checked again now and then while nobody looks", async () => {
    const app = await start({ state: "error", unchecked: true });
    app.replies.auth_check_again = down("Check your connection and retry.");
    await app.wait(minutes(21));
    expect(app.calls("auth_check_again")).toHaveLength(2);
    document.hasFocus = () => true;
    await app.wait(minutes(21));
    expect(app.calls("auth_check_again")).toHaveLength(2);
  });

  it("is checked again when the student looks, once a minute at most", async () => {
    const app = await start({ state: "error", unchecked: true });
    app.replies.auth_check_again = down("Check your connection and retry.");
    await app.focus();
    await app.focus();
    expect(app.calls("auth_check_again")).toHaveLength(1);
    await app.wait(minutes(2));
    await app.focus();
    expect(app.calls("auth_check_again")).toHaveLength(2);
  });

  it("leaves the page alone for a minute after a check, however long it took", async () => {
    const app = await start({ state: "error", unchecked: true });
    await app.focus();
    await app.wait(62_000);
    const ended = { state: "error", unchecked: true, revision: 2, apps: [] };
    await emit("auth:changed", ended);
    await app.wait(5_000);
    await app.focus();
    expect(app.calls("auth_check_again")).toHaveLength(1);
    await app.wait(minute);
    await app.focus();
    expect(app.calls("auth_check_again")).toHaveLength(2);
  });

  it("is the only one that is", async () => {
    for (const state of ["error", "signed_out"]) {
      const app = await start({ state });
      window.dispatchEvent(new Event("online"));
      await app.focus();
      await app.wait(minutes(21));
      expect(app.calls("auth_check_again")).toEqual([]);
    }
  });

  it("is told about when it has ended and nobody looks", async () => {
    const ended = async (saved = {}, looking = false) => {
      const app = await start({ state: "checking" }, saved);
      if (looking) document.hasFocus = () => true;
      await app.report({}, "signed_out", true);
      return app.notified;
    };
    expect(await ended()).toEqual(["Sign in to MIA++ again"]);
    expect(await ended({ "mia-notifications": off })).toEqual([]);
    expect(await ended({}, true)).toEqual([]);
  });
});

describe("starting with the computer", () => {
  const open = async (
    startup: boolean | null,
    saved: Record<string, string> = {},
    answers: Record<string, unknown> = {},
  ) => {
    const { opened, ...app } = await launch(
      script,
      ({ Workspace, tray }) => {
        const ws = new Workspace();
        ws.start();
        tray.load();
        return { ws, tray };
      },
      {
        answers: {
          desktop_autostart_get: startup,
          desktop_autostart_set: null,
          desktop_set_minimize_to_tray: null,
          ...answers,
        },
        saved,
      },
    );
    return { ...app, ...opened };
  };

  it("is asked once", async () => {
    const app = await open(false);
    expect(app.ws.startupOpen).toBe(true);
    app.ws.startupOpen = false;
    await app.wait(hour);
    expect(app.ws.startupOpen).toBe(false);
    const saved = {
      "mia-startup-asked": localStorage.getItem("mia-startup-asked")!,
    };
    expect((await open(false, saved)).ws.startupOpen).toBe(false);
  });

  it("is asked with the day on screen and nothing in the way, until answered", async () => {
    let arrive = () => {};
    const day = new Promise((resolve) => (arrive = () => resolve([])));
    const app = await open(false, {}, { mia_get_schedule: () => day });
    expect(app.ws.overlay).toBeNull();
    app.ws.checkInOpen = true;
    arrive();
    await app.wait();
    expect(app.ws.overlay).toBe("check-in");
    // Not over a menu or into a search either.
    const field = { tagName: "INPUT", closest: () => null };
    Object.assign(document, { activeElement: field });
    app.ws.checkInOpen = false;
    await app.wait();
    expect(app.ws.overlay).toBeNull();
    Object.assign(document, { activeElement: null });
    await app.wait(2 * minute);
    expect(app.ws.overlay).toBe("startup");
    app.ws.logoutOpen = true;
    app.ws.logoutOpen = false;
    await app.wait();
    expect(app.ws.overlay).toBe("startup");
    app.ws.startupOpen = false;
    await app.wait(hour);
    expect(app.ws.overlay).toBeNull();
  });

  it("is asked again when something else turned it off", async () => {
    const saved = async (on: boolean) => {
      const app = await open(false);
      app.ws.startupOpen = false;
      await app.tray.setStartup(true);
      if (!on) await app.tray.setStartup(false);
      return {
        "mia-startup-asked": localStorage.getItem("mia-startup-asked")!,
      };
    };
    expect((await open(false, await saved(true))).ws.startupOpen).toBe(true);
    expect((await open(false, await saved(false))).ws.startupOpen).toBe(false);
  });

  it("is not asked when it is on, cannot be, or would remind of nothing", async () => {
    expect((await open(true)).ws.startupOpen).toBe(false);
    expect((await open(null)).ws.startupOpen).toBe(false);
    const quiet = await open(false, { "mia-notifications": off });
    expect(quiet.ws.startupOpen).toBe(false);
  });

  it("ends when the tray is turned off, which stays off", async () => {
    const app = await open(true);
    app.tray.set(false);
    await app.wait();
    expect(app.tray.startup).toBe(false);
    expect(app.calls("desktop_autostart_set")).toEqual([{ enabled: false }]);
    const saved = { "mia-tray": localStorage.getItem("mia-tray")! };
    expect((await open(false, saved)).tray.enabled).toBe(false);
  });

  it("brings the tray back", async () => {
    const app = await open(false, { "mia-tray": "false" });
    await app.tray.setStartup(true);
    expect(app.tray.enabled).toBe(true);
    expect(app.calls("desktop_set_minimize_to_tray")).toEqual([
      { enabled: true },
    ]);
  });

  it("stays off when it is turned on and off at once", async () => {
    const app = await open(false, { "mia-tray": "false" });
    const on = app.tray.setStartup(true);
    await app.tray.setStartup(false);
    await on;
    expect(app.tray.startup).toBe(false);
    expect(app.tray.enabled).toBe(false);
    expect(localStorage.getItem("mia-startup-asked")).toBe("true");
  });

  it("changes nothing when the system refuses", async () => {
    const app = await open(false, { "mia-tray": "false" });
    const refusal = "Could not change whether MIA++ starts with the computer.";
    app.replies.desktop_autostart_set = down(refusal);
    await app.tray.setStartup(true);
    expect(app.tray.startup).toBe(false);
    expect(app.tray.enabled).toBe(false);
    expect(app.toasts).toEqual([refusal]);
  });
});

describe("Try again", () => {
  it("reads both parts of Classroom when both failed", async () => {
    const app = await openApp({
      answers: {
        classroom_get_submissions: down("Classroom is unavailable."),
        classroom_get_finished: down("Classroom is unavailable."),
      },
    });
    await app.ws.retryClassroomDetails();
    expect(app.calls("classroom_get_submissions")).toHaveLength(1);
    expect(app.calls("classroom_get_finished")).toHaveLength(1);
  });

  it("reads only the part that failed", async () => {
    const app = await openApp({
      answers: { classroom_get_finished: down("Classroom is unavailable.") },
    });
    await app.ws.retryClassroomDetails();
    expect(app.reads()).toEqual(["classroom_get_finished"]);
  });
});

describe("an event's sheet", () => {
  it("shows a status that arrives while it is open", async () => {
    const app = await openApp({
      answers: {
        classroom_get_timeline: timeline(work(1, now + day, "unknown")),
        classroom_get_submissions: down("Classroom is unavailable."),
      },
    });
    app.ws.openEvent(app.ws.deadlines[0]);
    expect(app.ws.selected?.submission).toBe("unknown");
    app.replies.classroom_get_submissions = {
      statuses: [{ id: 1, submission: "submitted" }],
      undated: [],
      complete: true,
    };
    await app.ws.retryClassroomDetails();
    expect(app.ws.selected?.submission).toBe("submitted");
  });

  it("keeps a class of another week on its own day", async () => {
    const app = await openApp({
      answers: { mia_get_schedule: [lesson("Jaringan Komputer")] },
    });
    const later = { ...app.ws.classes[0], date: "2026-12-14" };
    app.ws.openEvent(later);
    expect(app.ws.selected?.date).toBe("2026-12-14");
    app.ws.selected = null;
    expect(app.ws.selected).toBeNull();
  });

  it("keeps work that Classroom no longer lists", async () => {
    const app = await openApp({
      answers: { classroom_get_timeline: timeline(work(1, now + day)) },
    });
    app.ws.openEvent(app.ws.deadlines[0]);
    app.replies.classroom_get_timeline = timeline();
    await app.ws.classroom.load();
    expect(app.ws.deadlines).toEqual([]);
    expect(app.ws.selected?.title).toBe("Work 1");
  });
});

describe("the way into Schedule", () => {
  it("hides nothing an earlier link had hidden", async () => {
    const { ws } = await openApp();
    ws.showSchedule({ only: "deadlines" });
    expect(ws.schedule).toEqual({
      view: "timeline",
      date: undefined,
      classes: false,
      deadlines: true,
    });
    ws.showSchedule({ date: "2026-12-08", view: "week" });
    expect(ws.schedule).toEqual({
      view: "week",
      date: "2026-12-08",
      classes: true,
      deadlines: true,
    });
  });

  it("reaches the page when it is open already", async () => {
    const { ws } = await openApp();
    const open = ws.schedule;
    ws.showSchedule({ date: "2026-12-14" });
    expect(open.date).toBe("2026-12-14");
  });

  it("leads to today again the next day", async () => {
    const { ws, wait } = await openApp();
    ws.showSchedule({ date: "2026-12-14" });
    await wait(hour);
    expect(ws.schedule.date).toBe("2026-12-14");
    await wait(day);
    expect(ws.schedule.date).toBeUndefined();
  });

  it("says which days have deadlines only once Classroom answered", async () => {
    const app = await openApp({
      answers: { classroom_get_timeline: down("Classroom is unavailable.") },
    });
    expect(app.ws.firstDate).toBeNull();
    app.replies.classroom_get_timeline = timeline();
    await app.ws.classroom.load();
    expect(app.ws.firstDate).toBe("2026-09-08");
  });
});

describe("the search", () => {
  it("finds a weekly class this week and the next, among the work", async () => {
    const { ws } = await openApp({
      answers: {
        mia_get_schedule: [lesson("Kalkulus")],
        classroom_get_timeline: timeline(work(1, now + 2 * day)),
      },
    });
    expect(ws.nearEvents.map((event) => [event.date, event.title])).toEqual([
      ["2026-12-07", "Kalkulus (A)"],
      ["2026-12-09", "Work 1"],
      ["2026-12-14", "Kalkulus (A)"],
    ]);
  });

  it("has no weekly class once the lectures are over", async () => {
    for (const [week, dates] of [
      [16, ["2026-12-07"]],
      [17, []],
      [0, []],
    ] as const) {
      const { ws } = await openApp({
        answers: {
          mia_get_schedule: [lesson("Kalkulus")],
          mia_get_teaching_week: week,
        },
      });
      expect(ws.nearEvents.map((event) => event.date)).toEqual(dates);
      expect(ws.calendarEvents.map((event) => event.date)).toEqual(dates);
    }
  });
});

describe("reminders on a computer", () => {
  it("name a class only in a lecture week", async () => {
    for (const [week, notified] of [
      [16, ["Kalkulus (A) starts at 08:20"]],
      [17, []],
      [0, []],
    ] as const) {
      const app = await openApp({
        answers: {
          mia_get_schedule: [lesson("Kalkulus")],
          mia_get_teaching_week: () =>
            new Promise((answer) => setTimeout(answer, 3_000, week)),
        },
      });
      await app.wait(5_000);
      expect(app.notified).toEqual(notified);
    }
  });
});

describe("the Classroom course list", () => {
  const course = (id: number, name: string) => ({
    id,
    name,
    shortName: null,
    idNumber: null,
    url: `https://classroom.its.ac.id/course/view.php?id=${id}`,
  });

  it("is read again on a refresh, also after it failed", async () => {
    const app = await openApp({
      answers: { classroom_get_courses: down("Classroom is unavailable.") },
    });
    expect(app.ws.classroomCourses.error).toBe("Classroom is unavailable.");
    app.replies.classroom_get_courses = [course(7, "Algoritma (A)")];
    await app.ws.refresh();
    expect(app.ws.classroomCourses.data).toHaveLength(1);
    expect(app.ws.classroomCourses.error).toBe("");
  });

  it("is read again when Classroom connects again", async () => {
    const app = await openApp();
    await app.report({ classroom: "failed" });
    app.forget();
    await app.report({ classroom: "connected" });
    expect(app.calls("classroom_get_courses")).toHaveLength(1);
  });

  it("gives a course the tag its classes have", async () => {
    const app = await openApp({
      answers: {
        mia_get_schedule: [
          { ...lesson("Forensik Digital"), nama_mk_en: "Digital Forensic" },
        ],
        classroom_get_courses: [
          course(7, "Digital Forensic (A)"),
          course(8, "Academic Writing Clinic"),
        ],
      },
    });
    const identity = app.ws.classroomIdentity("Digital Forensic (A)");
    expect(identity).toBe("Forensik Digital");
    expect(app.store.courseLine(identity)).toEqual(
      app.store.courseLine(app.ws.classes[0].courseIdentity!),
    );
    // A course without classes has a colour of its own.
    expect(app.store.courseLine("Academic Writing Clinic").hue).toBe(
      courseHues[1],
    );
    // A search takes any of its names, or the code on the tag.
    const text = app.ws.classroomText("Digital Forensic (A)");
    for (const name of ["Digital Forensic", "Forensik Digital", "FD"])
      expect(text).toContain(name);
  });
});

describe("a downloaded update", () => {
  it("is mentioned once the window is in front, and only once", async () => {
    const { wait, focus, toasts } = await launch(
      script,
      ({ updates }) => updates.mount(),
      {
        answers: {
          desktop_update_supported: true,
          desktop_update_check: "1.0.0",
        },
      },
    );
    await wait(minute);
    expect(toasts).toEqual([]);

    await focus();
    await focus();
    await wait(2 * hour);
    expect(toasts).toEqual([
      "Update ready MIA++ 1.0.0 installs when you quit the app.",
    ]);
  });
});

describe("the rest of the store", () => {
  it("gives classes the first colours, before other Classroom courses", async () => {
    const names = ["Jaringan Komputer", "Basis Data Lanjut"];
    const app = await openApp({
      answers: {
        mia_get_schedule: names.map(lesson),
        classroom_get_timeline: timeline(
          work(1, now + day, "not_submitted", "Academic Writing Clinic"),
        ),
      },
    });
    const hues = ["Basis Data Lanjut", "Jaringan Komputer"].map(
      (name) => app.store.courseLine(name).hue,
    );
    expect(hues).toEqual(courseHues.slice(0, 2));
  });

  it("says in Indonesian that a link did not open", async () => {
    const app = await openApp({
      answers: { desktop_open_url: down("No browser.") },
      saved: { "mia-language": "id" },
    });
    app.ws.openExternal(null, "https://classroom.its.ac.id/");
    await app.wait();
    expect(app.toasts).toEqual([
      "Gagal membuka link di browser. Pastikan browser default sudah diatur, lalu coba lagi.",
    ]);
  });
});
