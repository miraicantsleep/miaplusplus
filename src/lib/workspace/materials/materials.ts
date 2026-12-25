import type { IconName } from "$lib/components/ui/Icon.svelte";
import { translate, type Language, type Message } from "../../i18n/messages";
import { addDays, formatDay, jakartaToday } from "../data";

export type MaterialKind = "file" | "folder" | "link" | "page" | "book";

export type Material = {
  id: number;
  name: string;
  kind: MaterialKind;
  url: string;
  /** The type Classroom's icon names for a file ("pdf", "powerpoint"). */
  fileType: string | null;
  /**
   * When the lecturer last saved it (Unix seconds). Null when that was
   * before the course started, or when Classroom gave no times.
   */
  updatedAt: number | null;
};

export type MaterialSection = {
  title: string;
  url: string | null;
  materials: Material[];
};

export type CourseMaterials = {
  id: number;
  name: string;
  url: string;
  sections: MaterialSection[];
  /** Classroom gave this course's times, so a missing one means "before". */
  dated: boolean;
};

export type ClassroomMaterials = {
  courses: CourseMaterials[];
  complete: boolean;
};

type Look = { label: Message; icon: IconName };

const kinds: Record<MaterialKind, Look> = {
  file: { label: "File", icon: "file" },
  folder: { label: "Folder", icon: "folder-simple" },
  link: { label: "Link", icon: "link-simple" },
  page: { label: "Page", icon: "article" },
  book: { label: "Book", icon: "book-open-text" },
};

/** Classroom's file icon names, as students know the formats. */
const fileTypes: Record<string, Look> = {
  pdf: { label: "PDF", icon: "file-pdf" },
  powerpoint: { label: "Slides", icon: "file-ppt" },
  document: { label: "Document", icon: "file-doc" },
  spreadsheet: { label: "Spreadsheet", icon: "file-xls" },
  archive: { label: "Archive", icon: "file-zip" },
  image: { label: "Image", icon: "file-image" },
  video: { label: "Video", icon: "file-video" },
  audio: { label: "Audio", icon: "file-audio" },
  text: { label: "Text", icon: "file-text" },
  sourcecode: { label: "Code", icon: "file-code" },
};

/** How a material is labelled and drawn: a file by its format when known. */
export function materialLook(material: Material): Look {
  return (
    (material.kind === "file" && material.fileType
      ? fileTypes[material.fileType]
      : undefined) ?? kinds[material.kind]
  );
}

function fold(text: string) {
  return text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();
}

/**
 * The courses with only the materials whose name, section or course
 * contains every word of `query`. A blank query keeps everything.
 */
export function filterMaterials(
  courses: CourseMaterials[],
  query: string,
  courseName: (course: CourseMaterials) => string = (course) => course.name,
): CourseMaterials[] {
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (!words.length) return courses;
  return courses
    .map((course) => {
      const name = courseName(course);
      const sections = course.sections
        .map((section) => ({
          ...section,
          materials: section.materials.filter((material) => {
            const text = fold(`${material.name} ${section.title} ${name}`);
            return words.every((word) => text.includes(word));
          }),
        }))
        .filter((section) => section.materials.length);
      return { ...course, sections };
    })
    .filter((course) => course.sections.length);
}

/** One line of the list: a material, or materials that differ only in a
 * bracketed part, such as "Assignment Instruction (Groups 1-3)" … "(Groups
 * 19-22)", which a student picks one of. */
export type MaterialRow =
  | { kind: "single"; material: Material }
  | {
      kind: "set";
      name: string;
      /** The word every variant starts with ("Groups"), said once. */
      label: string | null;
      variants: { text: string; material: Material }[];
      updatedAt: number | null;
    };

const bracketed = /^(.*\S)\s*\(([^()]+)\)\s*$/;

export function materialRows(materials: Material[]): MaterialRow[] {
  const bases = new Map<string, number>();
  const split = materials.map((material) => {
    const match = bracketed.exec(material.name.trim());
    if (!match) return null;
    const key = fold(match[1]);
    bases.set(key, (bases.get(key) ?? 0) + 1);
    return { key, base: match[1], text: match[2].trim() };
  });
  const rows: MaterialRow[] = [];
  const sets = new Map<string, Extract<MaterialRow, { kind: "set" }>>();
  materials.forEach((material, index) => {
    const part = split[index];
    if (!part || bases.get(part.key)! < 2) {
      rows.push({ kind: "single", material });
      return;
    }
    let set = sets.get(part.key);
    if (!set) {
      set = {
        kind: "set",
        name: part.base,
        label: null,
        variants: [],
        updatedAt: null,
      };
      sets.set(part.key, set);
      rows.push(set);
    }
    set.variants.push({ text: part.text, material });
    if (material.updatedAt !== null)
      set.updatedAt = Math.max(set.updatedAt ?? 0, material.updatedAt);
  });
  for (const set of sets.values()) {
    const first = set.variants[0].text.split(/\s+/)[0];
    const shared = set.variants.every(
      ({ text }) =>
        text.startsWith(`${first} `) && text.length > first.length + 1,
    );
    if (shared) {
      set.label = first;
      for (const variant of set.variants)
        variant.text = variant.text.slice(first.length + 1).trim();
    }
  }
  return rows;
}

export function rowUpdatedAt(row: MaterialRow): number | null {
  return row.kind === "set" ? row.updatedAt : row.material.updatedAt;
}

/** A key for the row in a list, stable while its materials are. */
export function rowKey(row: MaterialRow): string {
  return row.kind === "set"
    ? `set-${row.variants[0].material.id}`
    : String(row.material.id);
}

/** The section's title, or "" when it only repeats its one material. */
export function sectionTitle(section: MaterialSection): string {
  const title = section.title.trim();
  const [only, ...rest] = section.materials;
  return !rest.length && fold(only?.name.trim() ?? "") === fold(title)
    ? ""
    : title;
}

export type MaterialSort = "oldest" | "newest";

export type OrderedSection = {
  section: MaterialSection;
  rows: MaterialRow[];
};

/**
 * Orders a course's sections and rows chronologically (oldest or newest first)
 * while keeping sections intact. Undated items sit at the start for "oldest"
 * (like course syllabi) and at the end for "newest"; ties keep Classroom's
 * forward or reversed order.
 */
export function orderedSections(
  sections: MaterialSection[],
  order: MaterialSort,
): OrderedSection[] {
  const newest = order === "newest";
  return sections
    .map((section, sectionIndex) => {
      const rows = materialRows(section.materials)
        .map((row, index) => ({ row, index, at: rowUpdatedAt(row) }))
        .sort((a, b) =>
          newest
            ? (b.at ?? -Infinity) - (a.at ?? -Infinity) || b.index - a.index
            : (a.at ?? -Infinity) - (b.at ?? -Infinity) || a.index - b.index,
        )
        .map(({ row }) => row);
      const times = rows
        .map(rowUpdatedAt)
        .filter((time): time is number => time !== null);
      const stamp = times.length
        ? newest
          ? Math.max(...times)
          : Math.min(...times)
        : null;
      return { section, rows, stamp, sectionIndex };
    })
    .sort((a, b) =>
      newest
        ? (b.stamp ?? -Infinity) - (a.stamp ?? -Infinity) ||
          b.sectionIndex - a.sectionIndex
        : (a.stamp ?? -Infinity) - (b.stamp ?? -Infinity) ||
          a.sectionIndex - b.sectionIndex,
    )
    .map(({ section, rows }) => ({ section, rows }));
}

/** The Jakarta calendar date of a Unix time, as YYYY-MM-DD. */
export function jakartaDateOf(seconds: number): string {
  return jakartaToday(new Date(seconds * 1000));
}

/** "Today", "Yesterday", "18 Oct", or "18 Oct 2025" from another year. */
export function changedLabel(
  seconds: number,
  today: string,
  language: Language = "en",
): string {
  const date = jakartaDateOf(seconds);
  if (date === today) return translate(language, "Today");
  if (date === addDays(today, -1)) return translate(language, "Yesterday");
  return formatDay(
    date,
    {
      day: "numeric",
      month: "short",
      ...(date.slice(0, 4) === today.slice(0, 4) ? {} : { year: "numeric" }),
    },
    language === "id" ? "id-ID" : "en-GB",
  );
}

/** Changed in the last 7 days (Jakarta dates), the rows drawn in full ink. */
export function isRecent(seconds: number | null, today: string): boolean {
  return seconds !== null && jakartaDateOf(seconds) > addDays(today, -7);
}

/** A row with where it sits, for the newest-first list. */
export type PlacedRow = {
  course: CourseMaterials;
  section: MaterialSection;
  row: MaterialRow;
};

/** Every row across courses, last changed first; undated rows keep
 * Classroom's order at the end. */
export function latestRows(courses: CourseMaterials[]): PlacedRow[] {
  const placed = courses.flatMap((course) =>
    course.sections.flatMap((section) =>
      materialRows(section.materials).map((row) => ({ course, section, row })),
    ),
  );
  return placed
    .map((item, index) => ({ item, index, at: rowUpdatedAt(item.row) }))
    .sort(
      (a, b) => (b.at ?? -Infinity) - (a.at ?? -Infinity) || a.index - b.index,
    )
    .map(({ item }) => item);
}

export type LatestBucketId = "recent" | "earlier" | "before";

export type LatestBucket = {
  id: LatestBucketId;
  items: PlacedRow[];
};

/** Groups chronological rows into this week, earlier, and undated. */
export function latestBuckets(
  rows: PlacedRow[],
  today: string,
): LatestBucket[] {
  const buckets: Record<LatestBucketId, PlacedRow[]> = {
    recent: [],
    earlier: [],
    before: [],
  };
  for (const item of rows) {
    const at = rowUpdatedAt(item.row);
    if (at === null) buckets.before.push(item);
    else if (isRecent(at, today)) buckets.recent.push(item);
    else buckets.earlier.push(item);
  }
  return (["recent", "earlier", "before"] as const)
    .filter((id) => buckets[id].length)
    .map((id) => ({ id, items: buckets[id] }));
}

/** The latest change in these courses, if Classroom gave any. */
export function lastChange(courses: CourseMaterials[]): number | null {
  let latest: number | null = null;
  for (const course of courses)
    for (const section of course.sections)
      for (const material of section.materials)
        if (material.updatedAt !== null)
          latest = Math.max(latest ?? 0, material.updatedAt);
  return latest;
}

export function materialCount(course: CourseMaterials): number {
  return course.sections.reduce(
    (total, section) => total + section.materials.length,
    0,
  );
}

/** Sample materials for the browser preview, on the sample courses. */
export function sampleMaterials(): ClassroomMaterials {
  // Times relative to now, so the sample always has something recent.
  const now = Math.floor(Date.now() / 1000);
  const day = 86_400;
  const item = (
    id: number,
    name: string,
    kind: MaterialKind,
    fileType: string | null = null,
    daysAgo: number | null = null,
  ): Material => ({
    id,
    name,
    kind,
    url: "",
    fileType,
    updatedAt: daysAgo === null ? null : now - daysAgo * day - 3_600,
  });
  return {
    complete: true,
    courses: [
      {
        id: 1,
        name: "Jaringan Komputer (A)",
        url: "",
        sections: [
          {
            title: "Week 1: Introduction",
            url: null,
            materials: [
              item(101, "Course outline", "file", "pdf"),
              item(102, "Lecture 1: Network layers", "file", "powerpoint", 40),
            ],
          },
          {
            title: "Week 2: Physical layer",
            url: null,
            materials: [
              item(
                103,
                "Lecture 2: Signals and media",
                "file",
                "powerpoint",
                33,
              ),
              item(104, "Lab 1 guide", "page", null, 33),
              item(105, "Packet Tracer download", "link", null, 33),
            ],
          },
          {
            title: "Lab 2: Subnetting",
            url: null,
            materials: [
              item(106, "Lab 2 guide (Groups 1-4)", "page", null, 1),
              item(107, "Lab 2 guide (Groups 5-8)", "page", null, 1),
              item(108, "Lab 2 guide (Groups 9-12)", "page", null, 0),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 2,
        name: "Rekayasa Perangkat Lunak (B)",
        url: "",
        sections: [
          {
            title: "Course materials",
            url: null,
            materials: [
              item(201, "All slides", "folder", null, 6),
              item(202, "Software Engineering, 10th ed.", "book"),
              item(203, "Project template", "file", "archive", 12),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 3,
        name: "Interaksi Manusia dan Komputer (B)",
        url: "",
        sections: [
          {
            title: "Week 10: Prototyping",
            url: null,
            materials: [
              item(301, "Paper prototypes", "file", "powerpoint", 13),
              item(302, "Interview consent form", "file", "document", 13),
            ],
          },
          {
            title: "Week 11: Usability testing",
            url: null,
            materials: [
              item(303, "Planning a usability test", "file", "powerpoint", 2),
              item(304, "Observation sheet", "file", "spreadsheet", 2),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 4,
        name: "Basis Data Lanjut (C)",
        url: "",
        sections: [
          {
            title: "Query optimisation",
            url: null,
            materials: [
              item(401, "Reading query plans", "file", "pdf", 9),
              item(402, "Index lab", "page", null, 9),
              item(403, "Sample database", "file", "archive", 16),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 5,
        name: "Manajemen Proyek Perangkat Lunak (A)",
        url: "",
        sections: [
          {
            title: "Planning",
            url: null,
            materials: [
              item(501, "Estimation and scheduling", "file", "powerpoint", 22),
              item(502, "Risk register template", "file", "spreadsheet", 11),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 6,
        name: "Kecerdasan Buatan (B)",
        url: "",
        sections: [
          {
            title: "Search",
            url: null,
            materials: [
              item(601, "Informed search and A*", "file", "powerpoint", 18),
              item(602, "Search exercises", "file", "pdf", 18),
              item(603, "Maze solver starter code", "file", "sourcecode", 11),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 7,
        name: "Keamanan Informasi (A)",
        url: "",
        sections: [
          {
            title: "Network security",
            url: null,
            materials: [
              item(701, "TLS, step by step", "file", "pdf", 7),
              item(702, "Recorded lecture", "link", null, 14),
              item(703, "Firewall lab", "page", null, 21),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 8,
        name: "Bahasa Inggris (F)",
        url: "",
        sections: [
          {
            title: "Academic writing",
            url: null,
            materials: [
              item(801, "Paraphrasing and citing", "file", "pdf", 25),
              item(802, "Essay outline", "file", "document", 32),
            ],
          },
        ],
        dated: true,
      },
      {
        id: 9,
        name: "Probabilitas dan Statistika (B)",
        url: "",
        sections: [],
        dated: true,
      },
    ],
  };
}
