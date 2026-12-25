import { courseKey } from "../../components/course/key";
import type { Language } from "../../i18n/messages";
import type {
  AgendaEvent,
  AttendanceCourse,
  ClassroomCourse,
  MiaCourse,
} from "../data";
import { classroomCourseFor } from "./match";

const normalize = (value: string | null | undefined) =>
  value?.trim().toUpperCase() ?? "";

/** Match an explicit section and append it once when MIA sends it separately. */
const sectionEnding = /\s*\(([a-z0-9]{1,4})\)\s*$/i;

export function classTitle(name: string, section?: string | null): string {
  const title = name.trim();
  const letter = section?.trim();
  if (
    !letter ||
    normalize(title.match(sectionEnding)?.[1]) === normalize(letter)
  )
    return title;
  return `${title} (${letter})`;
}

export function localizedName(
  language: Language,
  name: string | null | undefined,
  english: string | null | undefined,
  fallback = "",
): string {
  return (
    (language === "en" ? english?.trim() : name?.trim()) ||
    name?.trim() ||
    english?.trim() ||
    fallback
  );
}

type CourseName = Pick<
  MiaCourse,
  "nama_mk" | "nama_mk_en" | "kode_mk" | "kelas"
>;

/** The sample workspace has the same names in both locales as the live workspace. */
export const sampleEnglishNames: Readonly<Record<string, string>> = {
  "Rekayasa Perangkat Lunak": "Software Engineering",
  "Probabilitas dan Statistika": "Probability and Statistics",
  "Jaringan Komputer": "Computer Networks",
  "Praktikum Jaringan Komputer": "Computer Networks Laboratory",
  "Interaksi Manusia dan Komputer": "Human–Computer Interaction",
  Kewarganegaraan: "Civic Education",
  "Basis Data Lanjut": "Advanced Databases",
  "Manajemen Proyek Perangkat Lunak": "Software Project Management",
  "Kecerdasan Buatan": "Artificial Intelligence",
  "Keamanan Informasi": "Information Security",
  "Praktikum Basis Data": "Database Laboratory",
  "Bahasa Inggris": "English",
};

export class CourseNames {
  #byClass = new Map<string, CourseName>();
  #byAlias = new Map<string, CourseName[]>();
  #byMoodleName = new Map<string, CourseName[]>();

  constructor(courses: readonly CourseName[], classroom: ClassroomCourse[]) {
    for (const course of courses) {
      this.#byClass.set(this.#classKey(course.kode_mk, course.kelas), course);
      for (const key of new Set(
        [course.nama_mk, course.nama_mk_en ?? ""].map(courseKey),
      )) {
        if (key) this.#add(this.#byAlias, key, course);
      }
      const event = {
        title: course.nama_mk,
        courseCode: course.kode_mk,
        classLetter: course.kelas,
      };
      const moodle =
        classroomCourseFor(event, classroom) ??
        (course.nama_mk_en
          ? classroomCourseFor(
              { ...event, title: course.nama_mk_en },
              classroom,
            )
          : undefined);
      if (moodle) {
        const section = moodle.name.match(sectionEnding)?.[1];
        if (!section || normalize(section) === normalize(course.kelas))
          this.#add(this.#byMoodleName, normalize(moodle.name), course);
      }
    }
  }

  #add(index: Map<string, CourseName[]>, key: string, course: CourseName) {
    const courses = index.get(key) ?? [];
    courses.push(course);
    index.set(key, courses);
  }

  #classKey(code: string, section: string | null | undefined) {
    return `${normalize(code)}:${normalize(section)}`;
  }

  #byName(name: string, section?: string | null): CourseName | undefined {
    const courses = this.#byAlias.get(courseKey(name)) ?? [];
    const resolved = section
      ? courses.filter(
          (course) =>
            !course.kelas || normalize(course.kelas) === normalize(section),
        )
      : courses;
    return resolved.length === 1 ? resolved[0] : undefined;
  }

  #moodle(name: string): CourseName | undefined {
    const records = this.#byMoodleName.get(normalize(name));
    if (records) return records.length === 1 ? records[0] : undefined;
    return this.#byName(name, name.match(sectionEnding)?.[1]);
  }

  #name(language: Language, original: string, course?: CourseName) {
    return localizedName(
      language,
      course?.nama_mk ?? original,
      course?.nama_mk_en,
    );
  }

  classroomName(language: Language, original: string): string {
    const match = this.#moodle(original);
    return match
      ? classTitle(this.#name(language, original, match), match.kelas)
      : original;
  }

  /** What tags know the course by: MIA's name, as its classes have,
   *  so one course keeps one colour and code wherever it comes from. */
  classroomIdentity(original: string): string {
    return this.#moodle(original)?.nama_mk ?? original;
  }

  attendance(language: Language, course: AttendanceCourse) {
    const match = this.#byName(course.nama_mk, course.nama_kelas);
    return {
      title: classTitle(
        this.#name(language, course.nama_mk, match),
        course.nama_kelas,
      ),
      code: match?.kode_mk || undefined,
    };
  }

  event(language: Language, event: AgendaEvent): AgendaEvent {
    const original =
      event.sourceCourse ??
      (event.kind === "class" ? event.title : event.course);
    if (event.kind === "class") {
      const match =
        (event.courseCode
          ? this.#byClass.get(
              this.#classKey(event.courseCode, event.classLetter),
            )
          : undefined) ?? this.#byName(original, event.classLetter);
      return {
        ...event,
        title: classTitle(
          this.#name(language, original, match),
          event.classLetter,
        ),
        course: event.courseCode || event.course,
        sourceCourse: original,
        courseIdentity: match?.nama_mk ?? original,
      };
    }
    const match = this.#moodle(original);
    return {
      ...event,
      course: match
        ? classTitle(this.#name(language, original, match), match.kelas)
        : original,
      sourceCourse: original,
      courseIdentity: match?.nama_mk ?? original,
    };
  }
}
