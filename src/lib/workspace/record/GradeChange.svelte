<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { signedGrade } from "./record";

  /** A change in IPS from one semester to the next, as a signed badge. */
  let { change, from }: { change: number; from: number } = $props();
</script>

<Badge
  size="sm"
  tone={change > 0 ? "success" : change < 0 ? "danger" : "neutral"}
  icon={change > 0 ? "trend-up" : change < 0 ? "trend-down" : "minus"}
  ><span class="num">{signedGrade(change)}</span><span class="sr-only">
    {t("from semester")} {from}</span
  ></Badge
>
