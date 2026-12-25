<script lang="ts">
  import "$lib/styles/app.css";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { Tooltip } from "bits-ui";
  import { onMount } from "svelte";
  import { Toaster } from "svelte-sonner";
  import { theme } from "$lib/styles/theme.svelte";
  import { locale } from "$lib/i18n/locale.svelte";
  import AboutDialog from "$lib/updates/AboutDialog.svelte";
  import { android } from "$lib/platform";
  import { updates } from "$lib/updates/updates.svelte";
  import { tray } from "$lib/workspace/tray.svelte";

  let { children } = $props();
  onMount(() => theme.mount());
  onMount(() => updates.mount());
  // Also for the sign-in page: closing its window follows the setting too.
  onMount(() => {
    if (isTauri() && !android) tray.load();
  });
  $effect(() => locale.apply());
  $effect(() => {
    if (isTauri() && !android) tray.speak(locale.language);
  });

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

<Tooltip.Provider
  delayDuration={350}
  skipDelayDuration={200}
  ignoreNonKeyboardFocus
>
  {@render children()}
  <AboutDialog />
</Tooltip.Provider>

<Toaster
  theme={theme.resolved}
  position="bottom-right"
  closeButton
  toastOptions={{ duration: 5000 }}
/>
