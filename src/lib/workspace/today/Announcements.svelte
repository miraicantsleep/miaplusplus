<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { itsApps, jakartaToday, sampleAnnouncements } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { relativeTime } from "$lib/workspace/display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /** The latest posts in each course's announcements forum on Classroom. */
  const ws = getWorkspace();
  $effect(() => ws.ensureAnnouncements());

  const data = $derived(
    ws.demo ? sampleAnnouncements(ws.today) : ws.announcements.data,
  );
  const posts = $derived(data?.posts.slice(0, 5) ?? []);
  const loading = $derived(
    !ws.demo &&
      !data &&
      !ws.announcements.error &&
      ws.classroomState !== "failed",
  );
  const problem = $derived(
    ws.announcements.error && ws.announcements.updatedAt !== null
      ? serviceMessage(ws.announcements.error) +
          t(" Showing the last successful announcements.")
      : serviceMessage(ws.announcements.error),
  );

  function when(postedAt: string | null) {
    if (!postedAt) return "";
    const time = Date.parse(postedAt);
    if (!Number.isFinite(time)) return "";
    const day = jakartaToday(new Date(time));
    return ws.now - time < 7 * 86_400_000
      ? relativeTime(time, ws.now)
      : formatDay(day, { day: "numeric", month: "short" });
  }
</script>

<section class="block" aria-labelledby="news-title">
  <header class="block-head">
    <h2 id="news-title">{t("Announcements")}</h2>
    {#if data && !ws.demo}<span class="count num"
        >{data.coursesChecked}
        {data.coursesChecked === 1 ? t("course") : t("courses")}</span
      >{/if}
  </header>
  {#if problem}
    <div class="state">
      <p>{problem}</p>
      {#if ws.classroomState === "connected"}
        <Button
          size="sm"
          variant="ghost"
          icon="arrows-clockwise"
          disabled={ws.classroomBusy}
          onclick={() => ws.retryClassroom("announcements")}
          >{t("Try again")}</Button
        >
      {/if}
    </div>
  {/if}
  {#if loading}
    <div class="rows" role="status" aria-label={t("Loading announcements")}>
      {#each [82, 66, 74] as width (width)}
        <span class="skeleton" style="width: {width}%; height: 0.875rem"></span>
      {/each}
    </div>
  {:else if !posts.length && !problem}
    <p class="state">
      {ws.classroomState === "connected" || ws.demo
        ? t("No announcements in your current courses.")
        : t("Connect Classroom to see course announcements.")}
    </p>
  {:else if posts.length}
    <ul>
      {#each posts as post, index (`${post.course}-${post.id}`)}
        {@const url = post.url || itsApps[2].url}
        <li class="enter" style:--i={index}>
          <a
            href={url}
            target="_blank"
            rel="noopener noreferrer"
            onclick={(event) => ws.openExternal(event, url)}
          >
            <Icon name="megaphone" size={14} />
            <span class="text">
              <span class="title">{post.title}</span>
              <span class="meta">
                <CourseTag name={post.course} size="sm" />
                <span class="course">{ws.classroomName(post.course)}</span>
                {#if when(post.postedAt)}<span class="num"
                    >· {when(post.postedAt)}</span
                  >{/if}
              </span>
            </span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .rows {
    display: grid;
    gap: var(--space-2);
  }
  .state {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .state p {
    margin: 0;
  }
  ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  a {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    width: calc(100% + var(--row-inset) * 2);
    margin-inline: calc(var(--row-inset) * -1);
    padding: var(--space-2) var(--row-inset);
    border-radius: var(--radius-sm);
    color: var(--fg);
    text-decoration: none;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  a:hover {
    background: var(--hover);
  }
  a > :global(svg) {
    flex: none;
    margin-top: 0.25rem;
    color: var(--fg-muted);
  }
  .text {
    display: grid;
    gap: 0.125rem;
    min-width: 0;
  }
  .title {
    font-size: var(--text-sm);
    font-weight: 500;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    min-width: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .course {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
