<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { statusLabels, type MeetingStatus } from "./meetings";

  /** How a meeting went for the student, in a word. */
  let { status }: { status: MeetingStatus } = $props();
</script>

<span class={status}>{t(statusLabels[status])}</span>

<style>
  .present {
    color: var(--success);
  }
  .absent {
    color: var(--danger);
    font-weight: 600;
  }
</style>
