<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { semesterMeetings } from "./presensi";

  /** Where a course stands, on its way: the panel at the size it will have,
   *  with a blank for each meeting of a usual semester and for each line of
   *  the key under them. */
</script>

<div class="panel" role="status" aria-label={t("Loading attendance totals")}>
  <span class="skeleton headline"></span>
  <span class="skeleton need"></span>
  <span class="share">
    <span class="skeleton"></span>
    <span class="skeleton"></span>
  </span>
  <span class="card">
    {#each { length: semesterMeetings() } as _, index (index)}
      <span class="skeleton"></span>
    {/each}
  </span>
  <span class="key">
    {#each { length: 5 } as _, index (index)}
      <span class="skeleton"></span>
    {/each}
  </span>
</div>

<style>
  .panel {
    display: grid;
    gap: var(--space-3);
  }
  .skeleton {
    height: 1.25rem;
  }
  .headline {
    width: 18rem;
    max-width: 80%;
    height: 2.75rem;
  }
  .need {
    width: 40%;
  }
  .share {
    display: grid;
    grid-template-columns: 25% 25%;
    justify-content: space-between;
    gap: var(--space-2-5);
    margin-top: var(--space-4);
  }
  .card {
    display: grid;
    grid-template-columns: repeat(16, minmax(0, 1fr));
    gap: var(--space-1-5);
    margin-top: var(--space-2);
  }
  .card > .skeleton {
    height: 2.5rem;
    border-radius: var(--radius-sm);
  }
  .key {
    display: grid;
    grid-template-columns: repeat(5, 5.5rem);
    grid-auto-rows: 1.4rem;
    align-items: center;
    gap: var(--space-2) var(--space-6);
    margin-top: var(--space-1);
  }
  .key > .skeleton {
    height: 1rem;
  }
  @media (max-width: 47.99rem) {
    .headline {
      height: 2rem;
    }
    .share {
      grid-template-columns: 50%;
    }
    .card {
      grid-template-columns: repeat(8, minmax(0, 1fr));
    }
    .key {
      grid-template-columns: 1fr 1fr;
    }
  }
</style>
