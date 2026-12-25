import { describe, expect, it } from "vitest";
import { packSnapshot, unpackSnapshot } from "./snapshot";

const monday = Date.parse("2026-12-07T08:00:00+07:00");
const thursday = Date.parse("2026-12-10T14:05:00+07:00");
const names = ["timetable", "classroom", "skem"];

/** Saved by Rust and read back: JSON, stamped with one time. */
const stored = (data: Record<string, unknown> | null, savedAt: number) => ({
  savedAt,
  data: JSON.parse(JSON.stringify(data)) as Record<string, unknown>,
});

describe("packSnapshot and unpackSnapshot", () => {
  it("keep when each source was read, however often it is saved again", () => {
    const first = stored(
      packSnapshot({
        timetable: { data: ["Monday"], updatedAt: monday },
        classroom: { data: { deadlines: [] }, updatedAt: thursday },
        skem: { data: null, updatedAt: null },
      }),
      thursday,
    );
    const loaded = unpackSnapshot(first, names);
    expect(loaded).toEqual([
      { name: "timetable", data: ["Monday"], readAt: monday },
      { name: "classroom", data: { deadlines: [] }, readAt: thursday },
    ]);

    // The next launch saves again without having read the timetable.
    const later = thursday + 24 * 3_600_000;
    const again = stored(
      packSnapshot({
        timetable: { data: loaded[0].data, updatedAt: loaded[0].readAt },
        classroom: { data: { deadlines: [] }, updatedAt: later },
      }),
      later,
    );
    expect(unpackSnapshot(again, names)[0].readAt).toBe(monday);
  });

  it("read a snapshot from a version that kept no times", () => {
    const old = { savedAt: monday, data: { timetable: [], classroom: null } };
    expect(unpackSnapshot(old, names)).toEqual([
      { name: "timetable", data: [], readAt: monday },
    ]);
  });

  it("count an incomplete answer from when it was saved", () => {
    const data = packSnapshot({
      classroom: { data: { complete: false }, updatedAt: null },
    });
    expect(unpackSnapshot(stored(data, thursday), names)).toEqual([
      { name: "classroom", data: { complete: false }, readAt: thursday },
    ]);
  });

  it("ignore times that are damaged", () => {
    for (const times of [null, "soon", { timetable: "soon" }, [1]])
      expect(
        unpackSnapshot(
          { savedAt: monday, data: { timetable: [], "@readAt": times } },
          names,
        ),
      ).toEqual([{ name: "timetable", data: [], readAt: monday }]);
  });

  it("keep the times apart from every source", () => {
    // Any field name a source could have, even an awkward one.
    const sources = Object.fromEntries(
      ["readAt", "updatedAt", "savedAt", "times", "data"].map((name) => [
        name,
        { data: name, updatedAt: monday },
      ]),
    );
    const loaded = unpackSnapshot(
      stored(packSnapshot(sources), thursday),
      Object.keys(sources),
    );
    expect(loaded.map((item) => item.data)).toEqual(Object.keys(sources));
    expect(loaded.every((item) => item.readAt === monday)).toBe(true);
  });

  it("save nothing when no source has data", () => {
    expect(
      packSnapshot({ week: { data: null, updatedAt: monday } }),
    ).toBeNull();
  });
});
