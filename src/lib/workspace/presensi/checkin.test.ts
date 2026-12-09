import { describe, expect, it } from "vitest";
import type { AgendaEvent } from "../data";
import {
  alreadyCheckedInError,
  checkedIn,
  checkInModes,
  cleanCode,
  friendlyCheckInError,
  isLiveEvent,
  openForCheckIn,
  shouldPollLiveClass,
  startedAt,
  type LiveClass,
} from "./checkin";

const live = (extra: Partial<LiveClass> = {}): LiveClass => ({
  id_tm_kuliah: 9123,
  id_kelas: 77,
  nama_mk: "Jaringan Komputer",
  nama_mk_en: "Computer Networks",
  kelas: "A",
  kode_mk: "EF234302",
  jenis_tm: "H",
  status: "sedang_berlangsung",
  hadir_mhs: null,
  tm_mulai: "2026-12-02 07:31:00",
  ...extra,
});

describe("check-in", () => {
  it("is open only while the meeting runs and nothing is recorded", () => {
    expect(openForCheckIn(live())).toBe(true);
    expect(openForCheckIn(live({ hadir_mhs: "" }))).toBe(true);
    expect(openForCheckIn(live({ hadir_mhs: false }))).toBe(true);
    expect(openForCheckIn(live({ hadir_mhs: "H" }))).toBe(false);
    expect(openForCheckIn(live({ status: "belum_dimulai" }))).toBe(false);
    expect(openForCheckIn(live({ id_tm_kuliah: null }))).toBe(false);
    expect(openForCheckIn(null)).toBe(false);
    expect(checkedIn(live({ hadir_mhs: "H" }))).toBe(true);
    expect(checkedIn(live({ hadir_mhs: "" }))).toBe(false);
    expect(checkedIn(live({ hadir_mhs: "H", status: "selesai" }))).toBe(false);
  });

  it("offers the modes MIA's form allows", () => {
    expect(checkInModes("L")).toEqual(["L"]);
    expect(checkInModes("D")).toEqual(["D"]);
    expect(checkInModes("H")).toEqual(["L", "D"]);
    expect(checkInModes(null)).toEqual(["L", "D"]);
  });

  it("keeps six digits from typed or pasted text", () => {
    expect(cleanCode(" 042 133 ")).toBe("042133");
    expect(cleanCode("12-34-56-78")).toBe("123456");
    expect(cleanCode("abc")).toBe("");
  });

  it("reads the start time from a time or a timestamp", () => {
    expect(startedAt(live())).toBe("07:31");
    expect(startedAt(live({ tm_mulai: "08:05" }))).toBe("08:05");
    expect(startedAt(live({ tm_mulai: "2026-12-09T05:31:00.000000Z" }))).toBe(
      "12:31",
    );
    expect(startedAt(live({ tm_mulai: null }))).toBeNull();
  });

  it("maps raw MIA Presensi snake_case errors to readable messages", () => {
    expect(friendlyCheckInError("invalid_kode_akses")).toBe(
      "Wrong attendance code. Check the 6-digit code and try again.",
    );
    expect(friendlyCheckInError("kehadiran_mahasiswa_sudah_ditandai")).toBe(
      "You've already checked in to this class.",
    );
    expect(alreadyCheckedInError("kehadiran_mahasiswa_sudah_ditandai")).toBe(
      true,
    );
    expect(alreadyCheckedInError("invalid_kode_akses")).toBe(false);
    expect(friendlyCheckInError("some_new_mia_error")).toBe(
      "Some new mia error.",
    );
    expect(friendlyCheckInError("Plain sentence from MIA.")).toBe(
      "Plain sentence from MIA.",
    );
  });

  it("finds the timetable class by code and letter, else by name", () => {
    const event: AgendaEvent = {
      id: "x",
      kind: "class",
      title: "Computer Networks",
      course: "EF234302 class A",
      date: "2026-12-02",
      time: "07:30",
      courseCode: "EF234302",
      classLetter: "A",
    };
    expect(isLiveEvent(event, live())).toBe(true);
    expect(isLiveEvent({ ...event, classLetter: "B" }, live())).toBe(false);
    expect(
      isLiveEvent({ ...event, courseCode: undefined }, live({ kode_mk: null })),
    ).toBe(true);
    // MIA's timetable names classes in Indonesian.
    expect(
      isLiveEvent(
        { ...event, title: "Jaringan Komputer ", courseCode: undefined },
        live({ kode_mk: null }),
      ),
    ).toBe(true);
  });

  it("stops polling once checked in, and resumes for a back-to-back class", () => {
    const today = "2026-12-02";
    const classA: AgendaEvent = {
      id: "a",
      kind: "class",
      title: "Computer Networks",
      course: "EF234302 class A",
      date: today,
      time: "09:00",
      endTime: "10:50",
      courseCode: "EF234302",
      classLetter: "A",
    };
    const classB: AgendaEvent = {
      id: "b",
      kind: "class",
      title: "Digital Forensic",
      course: "EF234501 class T",
      date: today,
      time: "11:00",
      endTime: "12:50",
      courseCode: "EF234501",
      classLetter: "T",
    };
    const events = [classA, classB];
    const at = (hhmm: string) => Date.parse(`${today}T${hhmm}:00+07:00`);

    // Outside class window.
    expect(shouldPollLiveClass(events, today, at("08:40"), null)).toBe(false);
    // Inside class A window before check-in.
    expect(shouldPollLiveClass(events, today, at("09:05"), live())).toBe(true);
    // Checked in to class A -> stop polling for the rest of class A.
    const checkedInA = live({ hadir_mhs: "H" });
    expect(shouldPollLiveClass(events, today, at("09:10"), checkedInA)).toBe(
      false,
    );
    // 10 minutes before back-to-back class B -> resume polling even though live still shows class A.
    expect(shouldPollLiveClass(events, today, at("10:50"), checkedInA)).toBe(
      true,
    );
    // Checked in to class A, class B alone is now running -> must keep polling.
    expect(shouldPollLiveClass(events, today, at("11:05"), checkedInA)).toBe(
      true,
    );
    // Checked in to class B -> stop polling again.
    const checkedInB = live({
      kode_mk: "EF234501",
      kelas: "T",
      nama_mk: "Forensik Digital",
      nama_mk_en: "Digital Forensic",
      hadir_mhs: "H",
    });
    expect(shouldPollLiveClass(events, today, at("11:10"), checkedInB)).toBe(
      false,
    );
  });
});
