import { describe, expect, it } from "vitest";
import type { AgendaEvent } from "../data";
import { overview } from "./overview";

const today = "2026-12-01";
const at = (time: string, date = today) =>
  Date.parse(`${date}T${time}:00+07:00`);
const lesson = (
  id: string,
  time: string,
  endTime: string,
  date = today,
): AgendaEvent => ({
  id,
  kind: "class",
  title: id,
  course: id,
  date,
  time,
  endTime,
});
const due = (
  id: string,
  time: string,
  submission: AgendaEvent["submission"] = "not_submitted",
  date = today,
): AgendaEvent => ({
  id,
  kind: "deadline",
  title: id,
  course: id,
  date,
  time,
  submission,
});
const ids = (events: AgendaEvent[]) => events.map((event) => event.id);

describe("overview", () => {
  const day = [
    lesson("morning", "07:30", "10:00"),
    due("proposal", "12:00"),
    lesson("afternoon", "13:00", "14:40"),
    due("quiz", "23:59"),
    lesson("next-day", "08:00", "10:00", "2026-12-02"),
  ];

  it("leads with the class that is on now", () => {
    const view = overview(day, today, at("09:00"));
    expect(view.lead).toEqual({ event: day[0], state: "now" });
    expect(ids(view.items)).toEqual([
      "morning",
      "proposal",
      "afternoon",
      "quiz",
    ]);
  });

  it("leads with the soonest class or deadline between classes", () => {
    const view = overview(day, today, at("10:30"));
    expect(view.lead).toEqual({ event: day[1], state: "next" });
    expect(view.day).toBe(today);
  });

  it("keeps a class in front of a deadline that is due during it", () => {
    const events = [due("due", "09:30"), lesson("on", "09:00", "11:00")].sort(
      (a, b) => a.time.localeCompare(b.time),
    );
    const view = overview(events, today, at("09:10"));
    expect(view.lead?.event.id).toBe("on");
  });

  it("never leads with work that is handed in or needs nothing", () => {
    const events = [
      due("done", "17:00", "submitted"),
      due("offline", "18:00", "nothing_to_submit"),
      due("open", "23:59", "draft"),
    ];
    const view = overview(events, today, at("08:00"));
    expect(view.lead?.event.id).toBe("open");
    expect(ids(view.items)).toEqual(["done", "offline", "open"]);
  });

  it("leads with the next class once today is over, and still shows today", () => {
    const events = [
      lesson("over", "08:00", "10:00"),
      lesson("monday", "08:00", "10:30", "2026-12-07"),
    ];
    expect(overview(events, today, at("16:00"))).toEqual({
      lead: { event: events[1], state: "later" },
      day: today,
      items: [events[0]],
    });
  });

  it("shows the next class day when today has nothing on", () => {
    const events = [
      lesson("monday", "08:00", "10:30", "2026-12-07"),
      due("monday-report", "17:00", "not_submitted", "2026-12-07"),
      lesson("monday-lab", "13:00", "15:00", "2026-12-07"),
      lesson("tuesday", "08:00", "10:00", "2026-12-08"),
    ];
    const view = overview(events, today, at("16:00"));
    expect(view.lead).toEqual({ event: events[0], state: "later" });
    expect(view.day).toBe("2026-12-07");
    expect(ids(view.items)).toEqual(["monday", "monday-report", "monday-lab"]);
  });

  it("has no lead after the last class of the semester", () => {
    const events = [
      lesson("over", "08:00", "10:00"),
      due("later", "23:59", "not_submitted", "2026-12-20"),
    ];
    expect(overview(events, today, at("12:00"))).toEqual({
      day: today,
      items: [events[0]],
    });
  });

  it("ends a class at its end time", () => {
    const view = overview([day[0]], today, at("10:00"));
    expect(view.lead).toBeUndefined();
  });
});
