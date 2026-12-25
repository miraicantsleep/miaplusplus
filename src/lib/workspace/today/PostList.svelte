<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { itsApps, jakartaToday, type Announcement } from "../data";
  import { formatDay, timeAgo } from "../display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /** Posts from the courses' announcement forums, newest first. Each opens
   *  on Classroom. */
  let {
    posts,
    flat = false,
  }: {
    posts: Announcement[];
    /** Straight on the page, without a frame. */
    flat?: boolean;
  } = $props();
  const ws = getWorkspace();
  const classroom = itsApps[2].url;

  /** "2 h ago" within the week, then the date. */
  function posted(post: Announcement) {
    const time = Date.parse(post.postedAt ?? "");
    if (!Number.isFinite(time)) return "";
    return ws.now - time < 7 * 86_400_000
      ? timeAgo(time, ws.now)
      : formatDay(jakartaToday(new Date(time)), {
          day: "numeric",
          month: "short",
        });
  }
</script>

<ul class={["rows icons", { flat }]} aria-label={t("Announcements")}>
  {#each posts as post, index (`${post.course}-${post.id}`)}
    {@const url = post.url || classroom}
    <li class="enter" style:--i={index}>
      <a
        class="row"
        href={url}
        target="_blank"
        rel="noopener noreferrer"
        onclick={(event) => ws.openExternal(event, url)}
      >
        <span class="row-lead"><Icon name="megaphone" size={24} /></span>
        <span class="row-main">
          <span class="row-title">{post.title}</span>
          <span class="row-sub facts">
            <span class="fact-course"
              ><CourseTag
                name={ws.classroomIdentity(post.course)}
                size="sm"
              /><span>{ws.classroomName(post.course)}</span></span
            >
            {#if posted(post)}<span class="num">{posted(post)}</span>{/if}
          </span>
        </span>
        <Icon name="arrow-square-out" size={20} class="chev" />
      </a>
    </li>
  {/each}
</ul>

<style>
  .flat .row-sub {
    font-size: var(--text-xs);
  }
  @container rows (max-width: 41.99rem) {
    .row > :global(.chev) {
      display: none;
    }
  }
</style>
