<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import { notifications } from "../notify/notifications.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { phoneCalendar } from "./phone.svelte";

  const ws = getWorkspace();
  const chosen = $derived(phoneCalendar.prefs.calendar);

  // Already allowed once it is on, so the list comes without a question.
  $effect(() => {
    if (!ws.phoneCalendarOpen) return;
    untrack(() => {
      phoneCalendar.error = "";
      if (chosen) void phoneCalendar.connect();
    });
  });
</script>

<Dialog
  bind:open={ws.phoneCalendarOpen}
  title={t("Phone calendar")}
  description={t(
    "Shows your classes, exams and deadlines in a calendar on this phone. If that calendar syncs with Google, they appear on your other devices too.",
  )}
  width="30rem"
>
  <div class="body">
    {#if phoneCalendar.choices?.length}
      <fieldset disabled={phoneCalendar.busy}>
        <legend>{t("Add to this calendar")}</legend>
        {#each phoneCalendar.choices as choice (choice.id)}
          <label class="row">
            <input
              type="radio"
              name="phone-calendar"
              value={choice.id}
              checked={chosen?.id === choice.id}
              onchange={() => void phoneCalendar.choose(choice)}
            />
            <span class="row-main">
              <span>{choice.name}</span>
              {#if choice.account && choice.account !== choice.name}
                <span class="row-sub">{choice.account}</span>
              {/if}
            </span>
          </label>
        {/each}
      </fieldset>
    {/if}
    {#if chosen}
      <div class="options">
        <label class="row">
          <span class="row-main">{t("Deadlines too")}</span>
          <input
            type="checkbox"
            checked={phoneCalendar.prefs.deadlines}
            onchange={(event) =>
              phoneCalendar.setDeadlines(event.currentTarget.checked)}
          />
        </label>
        <label class="row">
          <span class="row-main">
            <span>{t("Alerts from the calendar")}</span>
            {#if phoneCalendar.prefs.alerts && notifications.prefs.enabled}
              <span class="row-sub"
                >{t("MIA++ notifies you too, so you may get two.")}</span
              >
            {/if}
          </span>
          <input
            type="checkbox"
            checked={phoneCalendar.prefs.alerts}
            onchange={(event) =>
              phoneCalendar.setAlerts(event.currentTarget.checked)}
          />
        </label>
      </div>
      <p>
        {t(
          "MIA++ only changes events it added. It updates them when you open the app and a few times a day in the background.",
        )}
      </p>
    {/if}
    {#if phoneCalendar.error}
      <p class="error" role="alert">{phoneCalendar.error}</p>
    {/if}
  </div>

  {#snippet footer()}
    {#if chosen}
      <Button
        disabled={phoneCalendar.busy}
        onclick={() => void phoneCalendar.turnOff()}
        >{t("Turn off and remove events")}</Button
      >
    {:else if !phoneCalendar.choices?.length}
      <Button
        variant="primary"
        disabled={phoneCalendar.busy}
        onclick={() => void phoneCalendar.connect()}
        >{t("Choose a calendar")}</Button
      >
    {/if}
  {/snippet}
</Dialog>

<style>
  .body {
    display: grid;
    gap: var(--space-4);
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    padding: 0 0 var(--space-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .row {
    align-items: center;
    padding-inline: 0;
    border-top: 1px solid var(--line);
    cursor: pointer;
  }
  fieldset .row:last-child,
  .options .row:last-child {
    border-bottom: 1px solid var(--line);
  }
  fieldset:has(~ .options) .row:last-child {
    border-bottom: 0;
  }
  input {
    flex: none;
    width: 1.25rem;
    height: 1.25rem;
    margin: 0;
    accent-color: var(--primary);
  }
  p {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .error {
    color: var(--danger);
  }
</style>
