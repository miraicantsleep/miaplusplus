import { afterEach, beforeAll, beforeEach, describe, expect, it } from "vitest";
import { compileStore, launch, startClock, stopClock } from "./testing/launch";

const now = Date.parse("2026-12-07T08:00:00+07:00");
const friday = now - 3 * 24 * 3_600_000;

/** An answer that can have parts missing, like most of Classroom's. */
type List = { items: string[]; complete: boolean };
const whole = (...items: string[]): List => ({ items, complete: true });
const partial = (...items: string[]): List => ({ items, complete: false });
const missing = "Some items could not be loaded.";

let script: string;
beforeAll(async () => {
  script = await compileStore();
});
beforeEach(() => startClock(now));
afterEach(stopClock);

/** Gives these answers one after another; an error is a failed read. */
function inTurn(answers: unknown[]) {
  return () => {
    const answer = answers.shift();
    if (answer instanceof Error) throw answer.message;
    return answer;
  };
}

/** A list that takes in what an incomplete answer adds, if anything. */
async function listSource(...answers: (List | Error)[]) {
  const { opened, wait } = await launch(
    script,
    ({ DashboardSource }) =>
      new DashboardSource<List>("read_list", "the list", {
        partialMessage: (data) => (data.complete ? "" : missing),
        merge: (data, older) => {
          if (data.complete) return data;
          const items = new Set([...older.items, ...data.items]);
          return items.size > older.items.length ? partial(...items) : older;
        },
      }),
    { answers: { read_list: inTurn(answers) } },
  );
  return { source: opened, wait };
}

describe("DashboardSource", () => {
  it("adds an incomplete answer to a snapshot without making it look new", async () => {
    const { source } = await listSource(partial("quiz"));
    source.hydrate(whole("report"), friday);
    await source.load();
    expect(source.data).toEqual(partial("report", "quiz"));
    expect(source.error).toBe(missing);
    expect(source.updatedAt).toBe(friday);
    expect(source.cached).toBe(false);
  });

  it("shows an incomplete answer on its own, with no time to go with it", async () => {
    const { source } = await listSource(partial("quiz"), partial("report"));
    await source.load();
    expect(source.data).toEqual(partial("quiz"));
    expect(source.error).toBe(missing);
    expect(source.updatedAt).toBeNull();
    // A second one adds to the first, and the two are still not the whole.
    await source.load();
    expect(source.data).toEqual(partial("quiz", "report"));
    expect(source.updatedAt).toBeNull();
  });

  it("leaves what is on screen when an incomplete answer adds nothing", async () => {
    const { source, wait } = await listSource(
      partial("report"),
      whole("report", "quiz"),
      partial("quiz"),
    );
    source.hydrate(whole("report"), friday);
    await source.load();
    expect(source).toMatchObject({ updatedAt: friday, cached: true });
    expect(source.error).toBe(missing);

    await source.load();
    await wait(3_600_000);
    await source.load();
    expect(source.data).toEqual(whole("report", "quiz"));
    expect(source).toMatchObject({ updatedAt: now, cached: false });
  });

  it("replaces everything with a whole answer, as of now", async () => {
    const { source } = await listSource(whole("quiz"));
    source.hydrate(whole("report"), friday);
    await source.load();
    expect(source.data).toEqual(whole("quiz"));
    expect(source).toMatchObject({ updatedAt: now, cached: false, error: "" });
  });

  it("keeps the snapshot and its time when the read fails", async () => {
    const { source } = await listSource(new Error("The service is down."));
    source.hydrate(whole("report"), friday);
    await source.load();
    expect(source.data).toEqual(whole("report"));
    expect(source).toMatchObject({ updatedAt: friday, cached: true });
    expect(source.error).toBe("The service is down.");
    expect(source.triedAt).toBe(now);
  });

  it("counts an unchanged number as read again", async () => {
    const { opened: week } = await launch(
      script,
      ({ DashboardSource }) => new DashboardSource<number>("week", "the week"),
      { answers: { week: 12 } },
    );
    week.hydrate(12, friday);
    await week.load();
    expect(week).toMatchObject({ data: 12, updatedAt: now, cached: false });
  });

  it("holds the answer itself, not a slower reactive copy of it", async () => {
    const answer = whole("report");
    const { source } = await listSource(answer);
    await source.load();
    expect(source.data).toBe(answer);
  });

  it("knows when its last read started, until it is cleared", async () => {
    const slow = () =>
      new Promise((answer) => setTimeout(() => answer(12), 10_000));
    const { opened: week, wait } = await launch(
      script,
      ({ DashboardSource }) => new DashboardSource<number>("week", "the week"),
      { answers: { week: slow } },
    );
    expect(week.triedAt).toBeNull();
    void week.load();
    await wait(5_000);
    // This one joins the read under way instead of starting another.
    void week.load();
    await wait(5_000);
    expect(week).toMatchObject({ triedAt: now, updatedAt: now + 10_000 });
    week.clear();
    expect(week.triedAt).toBeNull();
  });
});
