import { describe, expect, it } from "vitest";
import { courseKey } from "./key";
import { courseHues } from "./palette";
import { courseSlots } from "./slots";

const timetable = [
  "Rekayasa Perangkat Lunak",
  "Jaringan Komputer",
  "Basis Data Lanjut",
  "Kecerdasan Buatan",
];

const huesOf = (slots: Record<string, number>, names: string[]) =>
  names.map((name) => courseHues[slots[courseKey(name)]]);

describe("courseSlots", () => {
  it("gives the timetable's courses the first slots in name order", () => {
    expect(huesOf(courseSlots(timetable), timetable)).toEqual([
      290, 150, 210, 340,
    ]);
  });

  it("keeps every class's colour when Classroom adds a course", () => {
    // Sorts before every class, so by name alone it would move all of them.
    const slots = courseSlots(timetable, [
      "Academic Writing Clinic",
      "Jaringan Komputer (B)",
      ...timetable,
    ]);
    expect(huesOf(slots, timetable)).toEqual([290, 150, 210, 340]);
    expect(huesOf(slots, ["Academic Writing Clinic"])).toEqual([190]);
    // The class letter does not make another course of the same class.
    expect(Object.keys(slots)).toHaveLength(5);
  });

  it("orders a single list by name", () => {
    const names = ["Statistika", "Kalkulus", "Aljabar", "Kalkulus (A)"];
    expect(courseSlots(names)).toEqual({
      aljabar: 0,
      kalkulus: 1,
      statistika: 2,
    });
    expect(courseSlots([], names)).toEqual(courseSlots(names));
  });

  it("repeats the hues past the last slot and leaves out empty names", () => {
    const many = courseHues.map((_, index) =>
      String.fromCharCode(97 + index).repeat(3),
    );
    const slots = courseSlots(["", ...many], ["zzz"]);
    expect(slots.zzz).toBe(0);
    expect("" in slots).toBe(false);
  });
});
