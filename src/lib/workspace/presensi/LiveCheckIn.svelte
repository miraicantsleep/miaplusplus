<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { checkedIn, liveTitle, openForCheckIn } from "./checkin";

  /**
   * The class Presensi has open now: asks for its code, then says it is
   * done. Nothing at all while no class is open. The one `named` right above
   * it is not named again.
   */
  let { named }: { named?: string } = $props();
  const ws = getWorkspace();
  const title = $derived(ws.live && liveTitle(ws.live, locale.language, true));
</script>

{#if ws.live && openForCheckIn(ws.live)}
  <div class="check-in">
    <Icon name="user-check" size={24} />
    <p>
      <strong>{t("Check-in open")}</strong>
      {#if title !== named}<span>{title}</span>{/if}
    </p>
    <Button variant="primary" onclick={() => (ws.checkInOpen = true)}
      >{t("Check in")}</Button
    >
  </div>
{:else if ws.live && checkedIn(ws.live)}
  <p class="checked-in">
    <Icon name="check-circle" weight="fill" size={20} />
    {t("Checked in to {course}", { course: title ?? "" })}
  </p>
{/if}

<style>
  /* The accent tint reads before whatever is around it: this cannot wait. */
  .check-in {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
    background: var(--accent-soft);
    color: var(--accent-ink);
    animation: rise-in 320ms var(--ease-out) both;
  }
  .check-in p {
    display: flex;
    flex: 1000 1 0;
    flex-wrap: wrap;
    gap: 0 var(--space-2);
    min-width: 0;
    margin: 0;
  }
  .check-in > :global(button) {
    margin-inline-start: auto;
  }
  /* On a phone a name that does not fit beside the button goes above it. */
  @media (max-width: 47.99rem) {
    .check-in {
      gap: var(--space-2);
      padding-inline: var(--space-3);
    }
    .check-in p {
      display: grid;
      flex-basis: auto;
      max-width: calc(100% - 1.5rem - var(--space-2));
    }
  }
  strong {
    font-weight: 600;
  }
  .check-in p span {
    color: var(--fg);
  }
  .checked-in {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--fg-muted);
  }
  .checked-in :global(svg) {
    color: var(--success);
  }
</style>
