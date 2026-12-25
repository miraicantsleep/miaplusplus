import type { SwitcherCourse } from "$lib/components/course/CourseSwitcher.svelte";
import { t } from "$lib/i18n/locale.svelte";
import type { Workspace } from "../workspace.svelte";
import type { CourseMaterials } from "./materials";

export const latestHref = "/materials/latest";

export function courseHref(course: { id: number }): string {
  return `/materials/${course.id}`;
}

/** Courses with something posted first, both halves in Classroom's order. */
export function postedFirst(courses: CourseMaterials[]): CourseMaterials[] {
  return [
    ...courses.filter((course) => course.sections.length),
    ...courses.filter((course) => !course.sections.length),
  ];
}

/** Every Materials page, for the switcher in each one's heading. */
export function switcherCourses(ws: Workspace): SwitcherCourse[] {
  return [
    { href: latestHref, title: t("Latest"), icon: "clock" },
    ...postedFirst(ws.courseMaterials?.courses ?? []).map((course) => ({
      href: courseHref(course),
      title: ws.classroomName(course.name),
      name: ws.classroomIdentity(course.name),
    })),
  ];
}
