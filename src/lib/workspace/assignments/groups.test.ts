import { describe, expect, it } from "vitest";
import type { AgendaEvent } from "../data";
import {
  countIn,
  deadlineGroups,
  groupsInTab,
  type DeadlineGroup,
} from "./groups";

const today = "2026-12-28";
const due = (id: string, date: string, course = "Basis Data"): AgendaEvent => ({
  id,
  kind: "deadline",
  title: id,
  course,
  date,
  time: "23:59",
});
const shape = (groups: DeadlineGroup[]) =>
  groups.map((group) => [group.id, group.items.map((event) => event.id)]);

const upcoming = [
  due("tonight", "2026-12-28"),
  due("tomorrow", "2026-12-29", "Jaringan Komputer"),
  due("in two days", "2026-12-30"),
  due("in six days", "2027-01-03"),
  due("in a week", "2027-01-04"),
  due("next month", "2027-02-01", "Jaringan Komputer"),
];
const dateless = [due("some day", "1970-01-01")];
const past = [
  due("yesterday", "2026-12-27"),
  due("this morning", "2026-12-28", "Jaringan Komputer"),
];
const groups = deadlineGroups(upcoming, dateless, past, today);
const all = () => true;

describe("deadlineGroups", () => {
  it("splits what is still to come by day, across the new year", () => {
    expect(shape(groups)).toEqual([
      ["today", ["tonight"]],
      ["tomorrow", ["tomorrow"]],
      ["week", ["in two days", "in six days"]],
      ["later", ["in a week", "next month"]],
      ["dateless", ["some day"]],
      ["past", ["yesterday", "this morning"]],
    ]);
  });
});

describe("groupsInTab", () => {
  it("keeps passed work apart from the rest", () => {
    const ids = (tab: Parameters<typeof groupsInTab>[1]) =>
      groupsInTab(groups, tab, all).map((group) => group.id);
    expect(ids("upcoming")).toEqual([
      "today",
      "tomorrow",
      "week",
      "later",
      "dateless",
    ]);
    expect(ids("past")).toEqual(["past"]);
    expect(ids("all")).toEqual(groups.map((group) => group.id));
  });

  it("leaves out the groups nothing fits in", () => {
    const found = groupsInTab(
      groups,
      "all",
      (event) => event.course === "Jaringan Komputer",
    );
    expect(shape(found)).toEqual([
      ["tomorrow", ["tomorrow"]],
      ["later", ["next month"]],
      ["past", ["this morning"]],
    ]);
    expect(countIn(found)).toBe(3);
    expect(countIn(groupsInTab(groups, "all", () => false))).toBe(0);
  });
});
