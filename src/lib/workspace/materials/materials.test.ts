import { describe, expect, it } from "vitest";
import {
  changedLabel,
  filterMaterials,
  latestBuckets,
  latestRows,
  materialRows,
  materialCount,
  materialLook,
  orderedSections,
  rowKey,
  sectionTitle,
  type CourseMaterials,
  type Material,
} from "./materials";

const material = (
  id: number,
  name: string,
  kind: Material["kind"] = "file",
  fileType: string | null = null,
  updatedAt: number | null = null,
): Material => ({ id, name, kind, url: "", fileType, updatedAt });

const courses: CourseMaterials[] = [
  {
    id: 1,
    name: "Interaksi Manusia dan Komputer (B)",
    url: "",
    dated: true,
    sections: [
      {
        title: "Pertemuan 1",
        url: null,
        materials: [
          material(10, "PPT Pengantar IMK", "file", "pdf"),
          material(11, "Rekaman kelas", "link"),
        ],
      },
      {
        title: "Evaluasi Heuristik",
        url: null,
        materials: [material(12, "Bacaan", "page")],
      },
    ],
  },
  {
    id: 2,
    name: "Forensik Digital (T)",
    url: "",
    dated: true,
    sections: [
      {
        title: "Course Materials",
        url: null,
        materials: [material(20, "Slides", "folder")],
      },
    ],
  },
];

describe("materialLook", () => {
  it("names a file by its format when Classroom shows it", () => {
    expect(materialLook(material(1, "a", "file", "powerpoint"))).toEqual({
      label: "Slides",
      icon: "file-ppt",
    });
  });

  it("falls back to the kind for unknown or missing formats", () => {
    expect(materialLook(material(1, "a", "file", "unknown")).label).toBe(
      "File",
    );
    expect(materialLook(material(1, "a", "file")).label).toBe("File");
    expect(materialLook(material(1, "a", "link", "pdf")).label).toBe("Link");
  });
});

describe("filterMaterials", () => {
  it("keeps everything for a blank query", () => {
    expect(filterMaterials(courses, "  ")).toBe(courses);
  });

  it("matches every word across material, section and course", () => {
    const found = filterMaterials(courses, "interaksi pertemuan");
    expect(found.map((course) => course.id)).toEqual([1]);
    expect(found[0].sections.map((section) => section.title)).toEqual([
      "Pertemuan 1",
    ]);
    expect(materialCount(found[0])).toBe(2);
  });

  it("ignores case and accents, and drops what has no match", () => {
    const found = filterMaterials(courses, "HEURÍSTIK");
    expect(found).toHaveLength(1);
    expect(found[0].sections[0].materials.map((item) => item.id)).toEqual([12]);
    expect(filterMaterials(courses, "kalkulus")).toEqual([]);
  });

  it("searches the course name as the app shows it", () => {
    const found = filterMaterials(courses, "forensics", (course) =>
      course.id === 2 ? "Digital Forensics (T)" : course.name,
    );
    expect(found.map((course) => course.id)).toEqual([2]);
  });
});

describe("materialRows", () => {
  it("folds variants that differ only in brackets into one row", () => {
    const rows = materialRows([
      material(1, "Zoom link", "page"),
      material(2, "Assignment Instruction (Groups 1-3)", "page", null, 100),
      material(3, "Assignment Instruction (Groups 4-6)", "page", null, 300),
      material(4, "assignment instruction (Groups 19-22)", "page", null, 200),
      material(5, "Slides (draft)", "file"),
    ]);
    expect(rows.map((row) => row.kind)).toEqual(["single", "set", "single"]);
    const set = rows[1];
    if (set.kind !== "set") throw new Error("expected a set");
    expect(set.name).toBe("Assignment Instruction");
    expect(set.label).toBe("Groups");
    expect(set.variants.map((variant) => variant.text)).toEqual([
      "1-3",
      "4-6",
      "19-22",
    ]);
    expect(set.updatedAt).toBe(300);
  });

  it("keeps the whole bracket when the variants share no first word", () => {
    const rows = materialRows([
      material(1, "Lecture video (Part A)", "link"),
      material(2, "Lecture video (Bagian B)", "link"),
    ]);
    expect(rows).toHaveLength(1);
    const set = rows[0];
    if (set.kind !== "set") throw new Error("expected a set");
    expect(set.label).toBeNull();
    expect(set.variants.map((variant) => variant.text)).toEqual([
      "Part A",
      "Bagian B",
    ]);
  });
});

describe("rowKey", () => {
  it("names a row by its material, and a set by its first one", () => {
    const rows = materialRows([
      material(1, "Slides"),
      material(2, "Lab guide (Groups 1-4)"),
      material(3, "Lab guide (Groups 5-8)"),
    ]);
    expect(rows.map(rowKey)).toEqual(["1", "set-2"]);
  });
  it("keeps a set apart from a single material with the same id", () => {
    const [set] = materialRows([
      material(2, "Lab guide (Groups 1-4)"),
      material(3, "Lab guide (Groups 5-8)"),
    ]);
    const [single] = materialRows([material(2, "Lab guide")]);
    expect(rowKey(set)).not.toBe(rowKey(single));
  });
});

describe("sectionTitle", () => {
  const section = (title: string, ...names: string[]) => ({
    title,
    url: null,
    materials: names.map((name, index) => material(index, name)),
  });
  it("is dropped when the section only holds a material of that name", () => {
    expect(sectionTitle(section("Silabus", "Silabus"))).toBe("");
    expect(sectionTitle(section(" Silabus ", "silabus"))).toBe("");
  });
  it("stays when it says something the materials do not", () => {
    expect(sectionTitle(section("Pertemuan 1", "Silabus"))).toBe("Pertemuan 1");
    expect(sectionTitle(section("Silabus", "Silabus", "RPS"))).toBe("Silabus");
  });
  it("stays on a section that holds nothing", () => {
    expect(sectionTitle(section("Pertemuan 2"))).toBe("Pertemuan 2");
  });
});

describe("latestRows", () => {
  it("puts the last changed first and undated rows last, in course order", () => {
    const rows = latestRows([
      {
        id: 1,
        name: "A",
        url: "",
        dated: true,
        sections: [
          {
            title: "One",
            url: null,
            materials: [
              material(1, "Old", "page"),
              material(2, "Mid", "page", null, 200),
              material(3, "Older", "page"),
            ],
          },
          {
            title: "Two",
            url: null,
            materials: [material(4, "New", "page", null, 900)],
          },
        ],
      },
    ]);
    expect(
      rows.map(({ row }) => row.kind === "single" && row.material.name),
    ).toEqual(["New", "Mid", "Old", "Older"]);
  });
});

describe("latestBuckets", () => {
  const at = (date: string) => Date.parse(`${date}T10:00:00+07:00`) / 1000;
  it("separates items from the last week, earlier, and undated", () => {
    const rows = latestRows([
      {
        id: 1,
        name: "A",
        url: "",
        dated: true,
        sections: [
          {
            title: "One",
            url: null,
            materials: [
              material(1, "Today item", "page", null, at("2026-12-08")),
              material(2, "Six days ago", "page", null, at("2026-12-02")),
              material(3, "Older", "page", null, at("2026-11-10")),
              material(4, "Undated", "file"),
            ],
          },
        ],
      },
    ]);
    const buckets = latestBuckets(rows, "2026-12-08");
    expect(buckets.map((bucket) => [bucket.id, bucket.items.length])).toEqual([
      ["recent", 2],
      ["earlier", 1],
      ["before", 1],
    ]);
  });
});

describe("changedLabel", () => {
  // 2026-12-08 10:00 WIB.
  const at = (date: string) => Date.parse(`${date}T10:00:00+07:00`) / 1000;
  it("names today and yesterday, and dates the rest in Jakarta time", () => {
    expect(changedLabel(at("2026-12-08"), "2026-12-08")).toBe("Today");
    expect(changedLabel(at("2026-12-07"), "2026-12-08")).toBe("Yesterday");
    expect(changedLabel(at("2026-10-18"), "2026-12-08")).toBe("18 Oct");
    expect(changedLabel(at("2025-10-18"), "2026-12-08")).toBe("18 Oct 2025");
    // 23:30 UTC on the 7th is already the 8th in Surabaya.
    expect(
      changedLabel(Date.parse("2026-12-07T23:30:00Z") / 1000, "2026-12-08"),
    ).toBe("Today");
    expect(changedLabel(at("2026-10-18"), "2026-12-08", "id")).toBe("18 Okt");
  });
});

describe("orderedSections", () => {
  it("sorts sections and rows oldest-first or newest-first while preserving sections", () => {
    const sections = [
      {
        title: "Week 1",
        url: null,
        materials: [
          material(1, "Syllabus", "file"),
          material(2, "Slides 1", "file", "powerpoint", 100),
        ],
      },
      {
        title: "Week 2",
        url: null,
        materials: [
          material(3, "Slides 2", "file", "powerpoint", 300),
          material(4, "Lab 2", "page", null, 200),
        ],
      },
    ];
    const oldest = orderedSections(sections, "oldest");
    expect(oldest.map((s) => s.section.title)).toEqual(["Week 1", "Week 2"]);
    expect(
      oldest[0].rows.map((r) =>
        r.kind === "single" ? r.material.name : r.name,
      ),
    ).toEqual(["Syllabus", "Slides 1"]);
    expect(
      oldest[1].rows.map((r) =>
        r.kind === "single" ? r.material.name : r.name,
      ),
    ).toEqual(["Lab 2", "Slides 2"]);

    const newest = orderedSections(sections, "newest");
    expect(newest.map((s) => s.section.title)).toEqual(["Week 2", "Week 1"]);
    expect(
      newest[0].rows.map((r) =>
        r.kind === "single" ? r.material.name : r.name,
      ),
    ).toEqual(["Slides 2", "Lab 2"]);
    expect(
      newest[1].rows.map((r) =>
        r.kind === "single" ? r.material.name : r.name,
      ),
    ).toEqual(["Slides 1", "Syllabus"]);
  });
});
