<script lang="ts">
  import { locale } from "$lib/i18n/locale.svelte";
  import { allowanceText, type AttendanceRisk } from "./presensi";

  /** How many more meetings the student may miss, coloured once that needs
   *  a look: a warning with one or none left, danger only when the minimum
   *  is out of reach. */
  let { risk }: { risk: AttendanceRisk } = $props();
</script>

<span class={risk.state}>{allowanceText(risk, locale.language)}</span>

<style>
  .watch,
  .risk {
    color: var(--warning);
  }
  .over {
    color: var(--danger);
  }
</style>
