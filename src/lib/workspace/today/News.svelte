<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import PostList from "./PostList.svelte";

  /** The three latest posts from the courses' announcement forums. */
  const ws = getWorkspace();
  $effect(() => ws.ensureAnnouncements());

  /** Only what asking again can fix; the page says when Classroom is not
   *  there. */
  const error = $derived(
    ws.classroomState === "connected"
      ? serviceMessage(ws.announcements.error)
      : "",
  );
</script>

<section class="section" aria-labelledby="news-title">
  <header class="section-head">
    <h2 id="news-title">{t("Announcements")}</h2>
    <a class="more" href="/dashboard/announcements"
      >{t("All")}<Icon name="arrow-right" size={16} class="nudge" /></a
    >
  </header>
  {#if error}
    <div class="problem">
      <p class="quiet">{error}</p>
      <Button
        size="sm"
        icon="arrows-clockwise"
        loading={ws.classroomBusy}
        onclick={() => ws.retryClassroom("announcements")}
        >{t("Try again")}</Button
      >
    </div>
  {/if}
  {#if ws.posts?.length}
    <PostList flat posts={ws.posts.slice(0, 3)} />
  {:else if ws.announcementsLoading}
    <RowSkeletons flat icons label={t("Loading announcements")} count={3} />
  {:else if !error}
    <p class="quiet">
      {ws.posts
        ? t("No announcements in your current courses.")
        : t("Announcements are unavailable.")}
    </p>
  {/if}
</section>

<style>
  .problem {
    display: grid;
    justify-items: start;
    gap: var(--space-2-5);
  }
  .quiet {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
</style>
