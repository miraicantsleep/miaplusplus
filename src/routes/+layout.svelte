<script lang="ts">
  import "$lib/styles/app.css";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { Tooltip } from "bits-ui";
  import { onMount } from "svelte";
  import { Toaster } from "svelte-sonner";
  import { theme } from "$lib/styles/theme.svelte";
  import { locale } from "$lib/i18n/locale.svelte";
  import { android } from "$lib/platform";
  import { background } from "$lib/workspace/background.svelte";
  import AboutDialog from "$lib/updates/AboutDialog.svelte";
  import { updates } from "$lib/updates/updates.svelte";

  let { children } = $props();
  onMount(() => theme.mount());
  onMount(() => updates.mount());
  onMount(() => {
    if (isTauri() && !android) void background.load();
  });
  $effect(() => locale.apply());

  function onkeydown(event: KeyboardEvent) {
    if (
      isTauri() &&
      event.altKey &&
      !event.ctrlKey &&
      !event.metaKey &&
      event.key === "F4"
    ) {
      event.preventDefault();
      void invoke("desktop_quit").catch(() => {});
    }
  }
</script>

<svelte:window {onkeydown} />

<Tooltip.Provider delayDuration={350} skipDelayDuration={200}>
  {@render children()}
  <AboutDialog />
</Tooltip.Provider>

<Toaster
  theme={theme.resolved}
  position="bottom-right"
  closeButton
  toastOptions={{ duration: 5000 }}
/>
