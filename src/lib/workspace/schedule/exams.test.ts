import { describe, expect, it } from "vitest";
import type { AgendaEvent, Attendance, MiaCourse } from "../data";
import {
  collectExams,
  daysUntilDate,
  detectExamTag,
  upcomingExams,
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
    expect(daysUntilDate("2026-12-15", "2026-12-12")).toBe(3);
  });
});
