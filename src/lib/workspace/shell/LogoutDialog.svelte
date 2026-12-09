<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import { getWorkspace } from "../workspace.svelte";

  const ws = getWorkspace();
</script>

<Dialog
  bind:open={ws.logoutOpen}
  title={t("Log out of MIA++?")}
  description={t(
    "Ends your myITS session and clears the saved sign-in on this device.",
  )}
  width="26rem"
>
  {#snippet footer()}
    {#if ws.auth.message}<p class="error" role="alert">
        {ws.auth.message}
      </p>{/if}
    <Button variant="ghost" onclick={() => (ws.logoutOpen = false)}
      >{t("Cancel")}</Button
    >
    <Button
      variant="danger"
      icon="sign-out"
      loading={ws.auth.status.state === "signing_out"}
      disabled={ws.auth.busy}
      onclick={async () => {
        await ws.auth.action("auth_logout");
        if (!ws.auth.message) ws.logoutOpen = false;
      }}
      >{ws.auth.status.state === "signing_out"
        ? t("Logging out…")
        : t("Log out")}</Button
    >
  {/snippet}
</Dialog>

<style>
  .error {
    margin: 0 auto 0 0;
    align-self: center;
    color: var(--danger);
    font-size: var(--text-sm);
  }
</style>
