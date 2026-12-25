<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { localizedName } from "../classroom/course-names";
  import { miaDate } from "../data";
  import { dayLabel } from "../display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { courseHref } from "./courses";
  import type { LatestMeeting } from "./meetings";
  import StatusText from "./StatusText.svelte";

  /** The last meetings held in any course and how each was recorded, so a
   *  check-in can be seen to have counted. Each opens its course. */
  let { meetings }: { meetings: LatestMeeting[] } = $props();
  const ws = getWorkspace();
</script>

<section class="section" aria-labelledby="latest-title">
  <header class="section-head">
    <h2 id="latest-title">{t("Latest meetings")}</h2>
  </header>
  <ul class="rows">
    {#each meetings as { course, meeting, status }, index (index)}
      {@const date = miaDate(meeting.tanggal)}
      {@const topic = localizedName(
        locale.language,
        meeting.topik_kuliah,
        meeting.topik_kuliah_en,
      )}
      <li class="enter" style:--i={index}>
        <a class="row" href={courseHref(course)}>
          <span class="row-lead"><CourseTag name={course.nama_mk} /></span>
          <span class="row-main">
            <span class="row-title">{ws.attendanceName(course).title}</span>
            <span class="row-sub about wide-only num">
              {[
                meeting.pertemuan_ke != null &&
                  t("Meeting {number}", { number: meeting.pertemuan_ke }),
                topic,
              ]
                .filter(Boolean)
                .join(" · ")}
            </span>
            <span class="row-sub outcome num">
              {#if date}
                <time datetime={date}>{dayLabel(date, ws.today)}</time>
              {/if}
              <StatusText {status} />
            </span>
          </span>
        </a>
      </li>
    {/each}
  </ul>
</section>

<style>
  /* Enough to tell which meeting it was; the course's page has the rest. */
  .about {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* When it met, and at the end of the line how that went. */
  .outcome {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 var(--space-2);
  }
  /* With room, the date and the outcome have columns of their own, level with
     the tag however many lines the name takes. */
  @container rows (min-width: 42rem) {
    .row-main {
      grid-template-columns: minmax(0, 1fr) 15rem;
      column-gap: var(--space-4);
    }
    .outcome {
      grid-area: 1 / 2 / span 2;
      align-items: center;
      height: var(--row-text);
    }
  }
</style>
