<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import { tray } from "../tray.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /** Asked once. Reminders on a computer come only while MIA++ runs. */
  const ws = getWorkspace();
</script>

<Dialog
  bind:open={ws.startupOpen}
  title={t("Start MIA++ with the computer?")}
  description={t(
    "It waits in the background and reminds you of classes and deadlines. You can change this in the account menu.",
  )}
  width="30rem"
>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (ws.startupOpen = false)}
      >{t("Not now")}</Button
    >
    <Button
      variant="primary"
      onclick={() => {
        ws.startupOpen = false;
        void tray.setStartup(true);
      }}>{t("Turn on")}</Button
    >
  {/snippet}
</Dialog>
