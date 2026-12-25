<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import type { Message } from "$lib/i18n/messages";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import { modKey } from "../keys";
  import { viewOptions } from "../schedule/schedule";
  import {
    getWorkspace,
    sections,
    type ScheduleView,
  } from "../workspace.svelte";

  /** Written out, so a search for a text finds where it shows. */
  const viewNames: Record<ScheduleView, Message> = {
    timeline: "Timeline view",
    week: "Week view",
    day: "Day view",
    month: "Month view",
    agenda: "Agenda view",
  };

  /** Every key the app answers to: what works anywhere, then per page. */
  const ws = getWorkspace();
  const columns = $derived([
    [
      {
        title: t("Anywhere"),
        rows: [
          { label: t("Open search"), keys: [modKey(), "K"] },
          { label: t("Collapse or expand the sidebar"), keys: ["["] },
          { label: t("Show these shortcuts"), keys: ["?"] },
          { label: t("Close or go back"), keys: ["Esc"] },
        ],
      },
      {
        title: t("Go to"),
        rows: sections.map((section) => ({
          label: t(section.label),
          keys: ["G", section.key],
        })),
      },
    ],
    [
      {
        title: t("Schedule"),
        rows: [
          { label: t("Jump to today"), keys: ["T"] },
          { label: t("Previous or next period"), keys: ["J", "K"] },
          ...viewOptions.map(({ value, keys }) => ({
            label: t(viewNames[value]),
            keys: [keys],
          })),
        ],
      },
      {
        title: t("Assignments and materials"),
        rows: [
          { label: t("Filter assignments or materials"), keys: ["/"] },
          { label: t("Clear filters"), keys: ["Esc"] },
        ],
      },
    ],
  ]);
</script>

<Dialog
  bind:open={ws.shortcutsOpen}
  title={t("Keyboard shortcuts")}
  width="52rem"
>
  <div class="columns">
    {#each columns as groups, index (index)}
      <div>
        {#each groups as group (group.title)}
          <section>
            <h3 class="band">{group.title}</h3>
            <dl>
              {#each group.rows as row (row.label)}
                <div>
                  <dt>{row.label}</dt>
                  <dd><Kbd keys={row.keys} /></dd>
                </div>
              {/each}
            </dl>
          </section>
        {/each}
      </div>
    {/each}
  </div>
</Dialog>

<style>
  /* The dialog is the frame, so the lists run to its edges. */
  .columns {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    margin: 0 calc(var(--inset) * -1) calc(var(--inset) * -1);
    border-top: 1px solid var(--line);
  }
  .columns > div + div {
    border-inline-start: 1px solid var(--line);
  }
  section + section,
  dl > div {
    border-top: 1px solid var(--line);
  }
  dl,
  dd {
    margin: 0;
  }
  dl > div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    /* As tall as a band with its hairline, so both columns stay level. */
    min-height: calc(2.75rem + 1px);
    padding: var(--space-2) var(--inset);
  }
  /* Keycaps hide on touch screens, but a tablet that opened this has a
     keyboard. */
  dd > :global(.kbd) {
    display: inline-flex;
  }
  @media (max-width: 47.99rem) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
    .columns > div + div {
      border-inline-start: 0;
      border-top: 1px solid var(--line);
    }
  }
</style>
