<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import { modKey } from "../keys";
  import { getWorkspace, sections } from "../workspace.svelte";

  const ws = getWorkspace();
  const groups = $derived([
    {
      title: t("Anywhere"),
      rows: [
        { label: t("Open the command menu"), keys: [modKey(), "K"] },
        { label: t("Collapse or expand the sidebar"), keys: ["["] },
        { label: t("Show these shortcuts"), keys: ["?"] },
        ...sections.map((section) => ({
          label: t("Go to {value1}", { value1: t(section.label) }),
          keys: ["G", section.key],
        })),
      ],
    },
    {
      title: t("Schedule"),
      rows: [
        { label: t("Jump to today"), keys: ["T"] },
        { label: t("Previous or next period"), keys: ["J", "K"] },
        { label: t("Timeline view"), keys: ["L"] },
        { label: t("Week view"), keys: ["W"] },
        { label: t("Day view"), keys: ["D"] },
        { label: t("Month view"), keys: ["M"] },
        { label: t("Agenda view"), keys: ["A"] },
      ],
    },
    {
      title: t("Assignments and materials"),
      rows: [
        { label: t("Filter assignments or materials"), keys: ["/"] },
        { label: t("Clear filter or close dialog"), keys: ["Esc"] },
      ],
    },
  ]);
</script>

<Dialog
  bind:open={ws.shortcutsOpen}
  title={t("Keyboard shortcuts")}
  width="32rem"
>
  <div class="groups">
    {#each groups as group (group.title)}
      <section>
        <h3>{group.title}</h3>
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
</Dialog>

<style>
  .groups {
    display: grid;
    gap: var(--space-5);
  }
  h3 {
    margin: 0 0 var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  dl {
    margin: 0;
  }
  dl > div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: 2rem;
    border-bottom: 1px solid var(--line);
    font-size: var(--text-sm);
  }
  dl > div:last-child {
    border-bottom: 0;
  }
  dd {
    margin: 0;
  }
</style>
