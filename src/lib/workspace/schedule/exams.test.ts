import { describe, expect, it } from "vitest";
import type { AgendaEvent, Attendance, Meeting, MiaCourse } from "../data";
import {
  collectExams,
  detectExamTag,
  examOver,
  upcomingExams,
  type ExamItem,
} from "./exams";

describe("exams", () => {
  it("recognizes ITS exam labels without false positives", () => {
    expect(detectExamTag("ETS Pemrograman Web")).toBe("UTS");
    expect(detectExamTag("UTS - Evaluasi Tengah Semester")).toBe("UTS");
    expect(detectExamTag("Midterm Quiz")).toBe("UTS");
    expect(detectExamTag("EAS Jaringan Komputer")).toBe("UAS");
    expect(detectExamTag("Ujian Akhir Semester")).toBe("UAS");
    expect(detectExamTag("Final Exam")).toBe("UAS");
    expect(detectExamTag("Ujian Praktikum")).toBe("Exam");
    // Must not match substrings inside ordinary words.
    expect(detectExamTag("Digital Assets & Reusable Modules")).toBeNull();
    expect(detectExamTag("Assignment 2")).toBeNull();
  });

  it("collects and sorts exams from MIA special sessions, Presensi meetings, and Classroom", () => {
    const courses: MiaCourse[] = [
      {
        nama_mk: "Forensik Digital",
        nama_mk_en: "Digital Forensic",
        kode_mk: "EF234501",
        kelas: "T",
        jadwal_berulang: [],
        jadwal_khusus: [
          {
            nama_hari_en: null,
            nama_hari: null,
            tanggal: "2026-12-15",
            jam_mulai: "09:00",
            jam_selesai: "10:40",
            kode_ruang: "IF-105B",
            keterangan: "EAS",
          },
        ],
      },
    ];
    const attendance: Attendance = {
      courses: [
        {
          id_kelas: "k1",
          nama_mk: "Komputasi Awan",
          nama_kelas: "T",
          is_wajib_presensi: true,
        },
      ],
      stats: null,
      all: [
        {
          id_kelas: "k1",
          stats: { Ok: { hadir: 12, izin: 0, sakit: 0, alpa: 0 } },
          meetings: {
            Ok: [
              {
                pertemuan_ke: 16,
                tanggal: "2026-12-12",
                jam_mulai: "13:30",
                jam_selesai: "15:10",
                jenis_hadir: null,
                topik_kuliah: "Evaluasi Akhir Semester (EAS)",
                topik_kuliah_en: null,
                ruangan: "IF-108",
                dosen: null,
              },
              {
                pertemuan_ke: 15,
                tanggal: "2026-12-05",
                jam_mulai: "13:30",
                jam_selesai: "15:10",
                jenis_hadir: "H",
                topik_kuliah: "Kubernetes",
                topik_kuliah_en: null,
                ruangan: "IF-108",
                dosen: null,
              },
            ],
          },
          planned: 16,
        },
      ],
    };
    const deadlines: AgendaEvent[] = [
      {
        id: "classroom-9",
        kind: "deadline",
        activity: "quiz",
        title: "Final Exam Quiz",
        course: "Software Engineering",
        date: "2026-12-18",
        time: "11:00",
        url: "https://classroom.its.ac.id/mod/quiz/view.php?id=9",
      },
      {
        id: "classroom-10",
        kind: "deadline",
        activity: "assign",
        title: "Weekly Homework",
        course: "Software Engineering",
        date: "2026-12-11",
        time: "23:59",
      },
    ];

    const exams = collectExams({
      courses,
      attendance,
      deadlines,
      language: "en",
    });
    expect(exams.map((e) => [e.date, e.kind, e.source])).toEqual([
      ["2026-12-12", "UAS", "presensi"],
      ["2026-12-15", "UAS", "mia"],
      ["2026-12-18", "UAS", "classroom"],
    ]);
    expect(upcomingExams(exams, "2026-12-13").length).toBe(2);
    expect(upcomingExams(exams, "2026-12-13", 3).length).toBe(1);
  });

  it("knows when one is over", () => {
    const at = (time: string) => Date.parse(`2026-12-15T${time}+07:00`);
    const exam: ExamItem = {
      id: "calculus",
      kind: "UAS",
      title: "Kalkulus (A)",
      course: "Kalkulus (A)",
      date: "2026-12-15",
      time: "09:00",
      source: "mia",
    };
    const known = { ...exam, endTime: "10:40" };
    expect(examOver(known, at("10:39:00"))).toBe(false);
    expect(examOver(known, at("10:41:00"))).toBe(true);
    // Nobody says when it ends, so it may last all day.
    expect(examOver(exam, at("23:59:00"))).toBe(false);
    expect(examOver(exam, at("23:59:00") + 120_000)).toBe(true);
  });
});

describe("collectExams across sources", () => {
  const calculus = (
    ...dated: Partial<MiaCourse["jadwal_khusus"][number]>[]
  ): MiaCourse => ({
    nama_mk: "Kalkulus",
    nama_mk_en: "Calculus",
    kode_mk: "SM234101",
    kelas: "A",
    jadwal_berulang: [],
    jadwal_khusus: dated.map((slot) => ({
      nama_hari_en: null,
      nama_hari: null,
      tanggal: "2026-12-15",
      jam_mulai: "09:00",
      jam_selesai: "10:40",
      kode_ruang: "TW1-301",
      ...slot,
    })),
  });

  /** Presensi's one class, with a meeting of this topic at that start. */
  const attendance = (
    topik_kuliah: string | null,
    topik_kuliah_en: string | null,
    nama_kelas: string | null = "A",
  ): Attendance => {
    const meeting: Meeting = {
      pertemuan_ke: 16,
      tanggal: "2026-12-15",
      jam_mulai: "09:00",
      jam_selesai: "10:40",
      jenis_hadir: null,
      topik_kuliah,
      topik_kuliah_en,
      ruangan: "TW1-301",
      dosen: null,
    };
    return {
      courses: [
        {
          id_kelas: 7,
          nama_mk: "Kalkulus ",
          nama_kelas,
          is_wajib_presensi: true,
        },
      ],
      stats: null,
      all: [
        {
          id_kelas: "7",
          stats: { Ok: { hadir: 14, izin: 0, sakit: 0, alpa: 0 } },
          meetings: { Ok: [meeting] },
        },
      ],
    };
  };

  const quiz = (title: string, submission: AgendaEvent["submission"]) => ({
    id: `classroom-${title}`,
    kind: "deadline" as const,
    activity: "quiz" as const,
    submission,
    title,
    course: "Calculus (A)",
    date: "2026-12-18",
    time: "11:00",
  });

  const collect = (
    language: "en" | "id",
    courses: MiaCourse[],
    presensi: Attendance | null,
    deadlines: AgendaEvent[] = [],
  ) => collectExams({ courses, attendance: presensi, deadlines, language });

  it("lists an exam once when MIA and Presensi both have it", () => {
    for (const letter of ["A", "a ", null]) {
      const exams = collect(
        "en",
        [calculus({ keterangan: "EAS" })],
        attendance("EAS", "Final Exam", letter),
      );
      expect(exams).toHaveLength(1);
      expect(exams[0]).toMatchObject({
        source: "mia",
        kind: "UAS",
        title: "EAS",
        course: "Calculus (A)",
        location: "TW1-301",
      });
    }
    // Another class of the course sits its own exam.
    expect(
      collect(
        "en",
        [calculus({ keterangan: "EAS" }), { ...calculus(), kelas: "B" }],
        attendance("EAS", "Final Exam", "B"),
      ),
    ).toHaveLength(2);
  });

  it("fills in what MIA leaves out from the meeting", () => {
    const presensi = attendance("Evaluasi Tengah Semester", "Midterm");
    expect(
      collect(
        "id",
        [calculus({ kode_ruang: null, jam_selesai: null })],
        presensi,
      ),
    ).toMatchObject([
      {
        source: "mia",
        kind: "UTS",
        title: "Evaluasi Tengah Semester",
        endTime: "10:40",
        location: "TW1-301",
        url: "https://mia.its.ac.id/presensi/jadwal-perkuliahan",
      },
    ]);
    // MIA's own words and room stay.
    expect(
      collect(
        "id",
        [calculus({ kode_ruang: "TW2-101", keterangan: "Buku terbuka" })],
        presensi,
      ),
    ).toMatchObject([
      { kind: "UTS", title: "Buku terbuka", location: "TW2-101" },
    ]);
  });

  it("skips MIA's repeats but keeps a second room", () => {
    const rooms = collect(
      "en",
      [
        calculus(
          { kode_ruang: "TW1-301" },
          { kode_ruang: "TW1-301" },
          { kode_ruang: null },
          { kode_ruang: "TW1-302" },
        ),
      ],
      null,
    ).map((exam) => exam.location);
    expect(rooms).toEqual(["TW1-301", "TW1-302"]);
  });

  it("finds the same exams in either language", () => {
    for (const english of ["Mid-semester evaluation", "", " ", null]) {
      const presensi = attendance("Evaluasi Tengah Semester", english);
      const [exam] = collect("en", [calculus()], presensi);
      expect(exam).toMatchObject({
        source: "presensi",
        kind: "UTS",
        title: english?.trim() || "Evaluasi Tengah Semester",
        course: "Calculus (A)",
        courseIdentity: "Kalkulus",
      });
      expect(collect("id", [calculus()], presensi)).toMatchObject([
        {
          kind: "UTS",
          title: "Evaluasi Tengah Semester",
          course: "Kalkulus (A)",
        },
      ]);
    }
    // Only the English topic names it.
    expect(
      collect("id", [], attendance("Pertemuan 16", "Final Exam")),
    ).toMatchObject([
      { kind: "UAS", title: "Pertemuan 16", course: "Kalkulus (A)" },
    ]);
  });

  it("leaves out Classroom work that prepares for an exam", () => {
    const titles = [
      "Kisi-kisi UAS",
      "Kisi kisi ETS",
      "Kisi2 EAS",
      "Latihan soal UTS",
      "Pembahasan UTS",
      "Persiapan EAS",
      "Review UTS",
      "UTS Pelatihan K3",
    ];
    expect(
      collect(
        "en",
        [],
        null,
        titles.map((title) => quiz(title, "not_submitted")),
      ).map((exam) => exam.title),
    ).toEqual(["Review UTS", "UTS Pelatihan K3"]);
  });

  it("leaves out Classroom exams already handed in", () => {
    const submissions = [
      "submitted",
      "not_submitted",
      "nothing_to_submit",
      "unknown",
    ] as const;
    expect(
      collect(
        "en",
        [],
        null,
        submissions.map((submission) => quiz(`UTS ${submission}`, submission)),
      ).map((exam) => exam.title),
    ).toEqual(["UTS not_submitted", "UTS nothing_to_submit", "UTS unknown"]);
  });
});
