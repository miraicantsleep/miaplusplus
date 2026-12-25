<script lang="ts">
  import type { Snippet } from "svelte";
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import SyncNotices from "../shell/SyncNotices.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /**
   * What stands in for the materials while they load or when Classroom does
   * not answer, the same on every Materials page. `children` shows once
   * there is something to show, under a notice when it is not the latest.
   */
  let { waiting, children }: { waiting: Snippet; children: Snippet } = $props();
  const ws = getWorkspace();
  $effect(() => ws.ensureMaterials());

  const error = $derived(serviceMessage(ws.materials.error));
</script>

{#snippet retry()}
  <Button
    size="sm"
    icon="arrows-clockwise"
    loading={ws.materials.loading}
    onclick={() => ws.materials.load()}>{t("Try again")}</Button
  >
{/snippet}

{#if ws.classroomState === "failed" && !ws.demo}
  <SyncNotices services={["materials"]} />
{:else if error && ws.courseMaterials}
  <Notice action={retry}>{error}</Notice>
{/if}
{#if ws.courseMaterials}
  {@render children()}
{:else if ws.materialsLoading}
  {@render waiting()}
{:else}
  <EmptyState
    icon="cloud-slash"
    title={t("Materials are unavailable")}
    action={ws.classroomState === "connected" ? retry : undefined}
  >
    {ws.classroomState === "failed"
      ? t("Reconnect Classroom to load your materials.")
      : error || t("Classroom did not return your courses.")}
  </EmptyState>
{/if}
