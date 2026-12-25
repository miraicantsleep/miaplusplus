<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import Figures from "$lib/workspace/record/Figures.svelte";
  import { ipkMaximum } from "$lib/workspace/record/record";
  import { creditProgress, skemSource } from "$lib/workspace/record/skem";
  import SkemApplications from "$lib/workspace/record/SkemApplications.svelte";
  import SkemRequirements from "$lib/workspace/record/SkemRequirements.svelte";
  import { creditsToGo } from "$lib/workspace/record/summary";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /**
   * SKEM: the credits toward the target, what is still missing before
   * graduation, and each semester's application.
   */
  const ws = getWorkspace();
  $effect(() => ws.ensureSkem());

  /** S2 and S3 students have no SKEM requirement. */
  const applies = $derived(ws.skemRequired !== false);
  const source = $derived(skemSource(ws));
  const skem = $derived(source.data);
  const credits = $derived(creditProgress(skem));
  const url = $derived(
    skem?.applicationUrl || "https://kemahasiswaan.its.ac.id/beranda",
  );
</script>

{#snippet openKemahasiswaan()}
  <Button
    href={url}
    target="_blank"
    rel="noopener noreferrer"
    iconRight="arrow-square-out"
    onclick={(event: MouseEvent) => ws.openExternal(event, url)}
    >{t("Open Kemahasiswaan")}</Button
  >
{/snippet}

{#snippet retry()}
  <Button
    icon="arrows-clockwise"
    loading={ws.skem.loading}
    onclick={() => ws.skem.load()}>{t("Try again")}</Button
  >
{/snippet}

<PageHeader
  title="SKEM"
  back={{ href: "/record", label: t("Record") }}
  actions={applies && !ws.demo ? openKemahasiswaan : undefined}
>
  {#snippet context()}
    {#if skem?.complete}
      <span class="fact-plain"
        ><Badge tone="success" icon="seal-check"
          >{t("Requirement complete")}</Badge
        ></span
      >
    {/if}
  {/snippet}
</PageHeader>

<div class="page-body">
  {#if !applies}
    <EmptyState icon="graduation-cap" title={t("SKEM does not apply to you")}>
      {t("Only S1 and D4 students need SKEM to graduate.")}
      {#snippet action()}
        <Button href="/record">{t("Back to Record")}</Button>
      {/snippet}
    </EmptyState>
  {:else}
    <!-- With nothing to show yet, the failed state says the same and retries. -->
    {#if skem || ws.skemState === "failed"}
      <SyncNotices services={["skem"]} />
    {/if}
    {#if skem || source.loading}
      <Figures
        label={t("Progress at a glance")}
        loading={source.loading}
        figures={[
          {
            label: t("SKEM credits"),
            value: skem?.credits ?? null,
            of: skem?.target,
            meter: {
              label: t("SKEM credits"),
              text: t("{credits} of {target} credits", {
                credits: skem?.credits ?? 0,
                target: skem?.target ?? 0,
              }),
              start: credits ? `${credits.percent}${t("% earned")}` : "",
              end: credits ? creditsToGo(credits.left) : "",
            },
          },
          {
            label: t("IPK SKEM"),
            value: skem?.ipk ?? null,
            of: ipkMaximum,
            decimals: 2,
          },
        ]}
      />
      {#if skem}
        {#if skem.requirements?.length}
          <SkemRequirements requirements={skem.requirements} />
        {/if}
        <SkemApplications {skem} />
      {:else}
        <section class="section" aria-labelledby="requirements-title">
          <header class="section-head">
            <h2 id="requirements-title">{t("Graduation requirements")}</h2>
          </header>
          <RowSkeletons icons label={t("Loading SKEM")} />
        </section>
      {/if}
    {:else}
      <EmptyState
        icon="cloud-slash"
        title={t("SKEM is unavailable")}
        action={ws.skemState === "connected" ? retry : undefined}
      >
        {ws.skemState === "failed"
          ? t("Reconnect Kemahasiswaan to load your SKEM credits.")
          : serviceMessage(ws.skem.error)}
      </EmptyState>
    {/if}
  {/if}
</div>
