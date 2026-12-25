<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { formatDay, timeRange } from "../display-format.svelte";
  import type { ClassInfo } from "./courses";

  /** When and where a class meets each week, and who teaches it. */
  let { weekly, lecturers }: ClassInfo = $props();
</script>

<section class="section" aria-labelledby="class-title">
  <header class="section-head">
    <h2 id="class-title">{t("About this class")}</h2>
  </header>
  <ul class="rows icons">
    {#each weekly as event (event.id)}
      <li>
        <div class="row">
          <span class="row-lead"><Icon name="clock" size={26} /></span>
          <span class="row-main">
            <span class="row-title"
              >{formatDay(event.date, { weekday: "long" })}</span
            >
            <span class="row-sub facts num">
              <span>{timeRange(event)} WIB</span>
              {#if event.location}
                <span><span class="plate small">{event.location}</span></span>
              {/if}
            </span>
          </span>
        </div>
      </li>
    {/each}
    {#each lecturers as name (name)}
      <li>
        <div class="row">
          <span class="row-lead"
            ><Icon name="chalkboard-teacher" size={26} /></span
          >
          <span class="row-main">
            <span class="row-title">{name}</span>
            <span class="row-sub">{t("Lecturer")}</span>
          </span>
        </div>
      </li>
    {/each}
  </ul>
</section>

<style>
  /* A room that wraps keeps clear of the hours above it. */
  .row-sub {
    row-gap: var(--space-1);
  }
</style>
