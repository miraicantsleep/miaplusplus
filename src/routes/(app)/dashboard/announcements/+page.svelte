<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import PostList from "$lib/workspace/today/PostList.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /** The latest posts in each course's announcements forum on Classroom. */
  const ws = getWorkspace();
  $effect(() => ws.ensureAnnouncements());

  const error = $derived(serviceMessage(ws.announcements.error));
</script>

{#snippet retry()}
  <Button
    size="sm"
    icon="arrows-clockwise"
    loading={ws.classroomBusy}
    onclick={() => ws.retryClassroom("announcements")}>{t("Try again")}</Button
  >
{/snippet}

<PageHeader
  title={t("Announcements")}
  back={{ href: "/dashboard", label: t("Today") }}
/>

<div class="page-body">
  {#if ws.classroomState === "failed" && !ws.demo}
    <SyncNotices services={["announcements"]} />
  {:else if error && ws.posts?.length}
    <Notice action={retry}
      >{error}{ws.announcements.updatedAt === null
        ? ""
        : t(" Showing the last successful announcements.")}</Notice
    >
  {/if}
  {#if ws.posts?.length}
    <PostList posts={ws.posts} />
  {:else if ws.posts && !error}
    <EmptyState
      icon="megaphone"
      title={t("No announcements in your current courses.")}
    />
  {:else if ws.announcementsLoading}
    <RowSkeletons icons label={t("Loading announcements")} />
  {:else if error && ws.classroomState === "connected"}
    <EmptyState
      icon="cloud-slash"
      title={t("Announcements are unavailable.")}
      action={retry}>{error}</EmptyState
    >
  {:else}
    <EmptyState
      icon="cloud-slash"
      title={t("Announcements are unavailable.")}
    />
  {/if}
</div>
