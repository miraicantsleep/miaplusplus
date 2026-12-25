import { describe, expect, it } from "vitest";
import type { AgendaEvent, ClassroomCourse } from "../data";
import { classTitle, CourseNames } from "./course-names";

const course = {
  nama_mk: "Penulisan Ilmiah",
  nama_mk_en: "Scientific Writing",
  kode_mk: "EF234501",
  kelas: "A",
};

const classroom: ClassroomCourse = {
  id: 81,
  name: "Academic Writing (A)",
  shortName: "EF234501-A",
  idNumber: null,
  url: "https://classroom.its.ac.id/course/view.php?id=81",
};

const scheduled: AgendaEvent = {
  id: "meeting-1",
  kind: "class",
  title: course.nama_mk,
  course: "EF234501 class A",
  courseCode: course.kode_mk,
  classLetter: "A",
  date: "2026-12-04",
  time: "10:00",
};

describe("course display names", () => {
  it("switches languages without duplicating the section or mixing it into the code", () => {
    const names = new CourseNames([course], []);
    const english = names.event("en", scheduled);
    expect(english).toMatchObject({
      title: "Scientific Writing (A)",
      course: "EF234501",
      id: scheduled.id,
    });
    expect(names.event("id", english)).toMatchObject({
      title: "Penulisan Ilmiah (A)",
      course: "EF234501",
      courseIdentity: course.nama_mk,
    });
    expect(classTitle("Penulisan Ilmiah (A)", "A")).toBe(
      "Penulisan Ilmiah (A)",
    );
  });

  it("matches Classroom by enrolled metadata and keeps the title of the assignment", () => {
    const names = new CourseNames([course], [classroom]);
    const event = {
      ...scheduled,
      kind: "deadline" as const,
      title: "Week 12 reading",
      course: classroom.name,
    };
    expect(names.event("en", event)).toMatchObject({
      title: "Week 12 reading",
      course: "Scientific Writing (A)",
      sourceCourse: classroom.name,
    });
    expect(names.classroomName("id", classroom.name)).toBe(
      "Penulisan Ilmiah (A)",
    );
    expect(names.classroomName("en", "Independent Study")).toBe(
      "Independent Study",
    );
  });

  it("uses explicit sections and leaves ambiguous Moodle names alone", () => {
    const names = new CourseNames([course, { ...course, kelas: "B" }], []);
    expect(names.classroomName("en", "Penulisan Ilmiah")).toBe(
      "Penulisan Ilmiah",
    );
    expect(names.classroomName("en", "Penulisan Ilmiah (B)")).toBe(
      "Scientific Writing (B)",
    );
    expect(names.classroomName("en", "Penulisan Ilmiah (C)")).toBe(
      "Penulisan Ilmiah (C)",
    );
  });

  it("gives a Classroom course the identity its classes have", () => {
    const names = new CourseNames([course], [classroom]);
    expect(names.classroomIdentity(classroom.name)).toBe(
      names.event("en", scheduled).courseIdentity,
    );
    expect(names.classroomIdentity("Independent Study")).toBe(
      "Independent Study",
    );
  });

  it("uses the Indonesian name when no English title was supplied", () => {
    const names = new CourseNames([{ ...course, nama_mk_en: null }], []);
    expect(names.event("en", scheduled).title).toBe("Penulisan Ilmiah (A)");
  });
});
