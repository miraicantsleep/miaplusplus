<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import type { SkemRequirement } from "../data";

  /**
   * "Status Kelulusan SKEM Anda": each SKEM graduation requirement and
   * whether Kemahasiswaan counts it as met. Unmet ones come first.
   */
  let { requirements }: { requirements: SkemRequirement[] } = $props();

  const ordered = $derived(
    [...requirements].sort((a, b) => Number(a.met) - Number(b.met)),
  );
  const met = $derived(requirements.filter((item) => item.met).length);
  /** While some are unmet, the met ones fold into one row. */
  let showMet = $state(false);
  const canFold = $derived(met > 0 && met < requirements.length);
  const folded = $derived(!showMet && canFold);
  const shown = $derived(
    folded ? ordered.filter((item) => !item.met) : ordered,
  );
</script>

<section class="status" aria-labelledby="skem-status-title">
  <h3 id="skem-status-title">
    {t("Graduation requirements")}
    <span class="count num"
      >{t("{met} of {total} met", { met, total: requirements.length })}</span
    >
  </h3>
  <ul>
    {#each shown as item (item.label)}
      <li class:met={item.met}>
        <Icon
          name={item.met ? "check-circle" : "x-circle"}
          weight={item.met ? "fill" : "regular"}
          size={16}
        />
        <span class="text" lang={locale.language === "en" ? "id" : undefined}>
          <span class="label">{item.label}</span>
          {#if item.hint}<span class="hint">{item.hint}</span>{/if}
        </span>
        <span class="state">{item.met ? t("Done") : t("Not yet")}</span>
      </li>
    {/each}
    {#if folded}
      <li class="met toggle">
        <Icon name="check-circle" weight="fill" size={16} />
        <button
          type="button"
          class="link-button"
          aria-expanded="false"
          onclick={() => (showMet = true)}
          >{t(
            met === 1
              ? "Show {count} met requirement"
              : "Show {count} met requirements",
            { count: met },
          )}</button
        >
        <span class="state">{t("Done")}</span>
      </li>
    {:else if showMet && canFold}
      <li class="met toggle">
        <Icon name="check-circle" weight="fill" size={16} />
        <button
          type="button"
          class="link-button"
          aria-expanded="true"
          onclick={() => (showMet = false)}>{t("Hide met requirements")}</button
        >
        <span class="state"></span>
      </li>
    {/if}
  </ul>
  <p class="note">
    {t("Counts submitted SKEM portfolios only.")}
  </p>
</section>

<style>
  .status {
    display: grid;
    gap: var(--space-2);
  }
  h3 {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .count {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 400;
  }
  ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--space-2);
    padding: var(--space-1-5) 0;
    border-top: 1px solid var(--line);
    font-size: var(--text-sm);
  }
  li:first-child {
    border-top: 0;
  }
  li > :global(svg) {
    margin-top: 0.125rem;
    color: var(--danger);
  }
  li.met > :global(svg) {
    color: var(--success);
  }
  /* The fold toggle is one line in a taller button: centre the row so
     its icon, label and state share that line. */
  li.toggle {
    align-items: center;
  }
  li.toggle > :global(svg) {
    margin-top: 0;
  }
  .text {
    display: grid;
    gap: 0.125rem;
    min-width: 0;
  }
  .hint {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .state {
    color: var(--danger);
    font-size: var(--text-xs);
    font-weight: 600;
  }
  .met .state {
    color: var(--fg-muted);
    font-weight: 400;
  }
  .note {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
</style>
