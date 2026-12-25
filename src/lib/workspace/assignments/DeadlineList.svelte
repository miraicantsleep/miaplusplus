<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import DeadlineRows from "./DeadlineRows.svelte";
  import type { DeadlineGroup } from "./groups";

  /** Deadlines in one frame, group by group. */
  let { groups }: { groups: DeadlineGroup[] } = $props();
</script>

<div class="rows">
  {#each groups as group, index (group.id)}
    <section aria-labelledby="group-{group.id}">
      <h2 class="band" id="group-{group.id}">
        {t(group.title)}<span class="n num">{group.items.length}</span>
      </h2>
      <DeadlineRows
        items={group.items}
        passed={group.id === "past"}
        start={index * 2}
      />
    </section>
  {/each}
</div>
