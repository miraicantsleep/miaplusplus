<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import { getWorkspace } from "../workspace.svelte";

  const ws = getWorkspace();
  /** Asked for in this dialog, so what comes of it is said here too. */
  let asked = $state(false);
  /** ITS ends the session a moment later. Until then the dialog stays: the
   *  sign-in page takes its place, or it says why the session goes on. */
  const leaving = $derived(
    asked && (ws.auth.busy || ws.auth.status.state === "signed_out"),
  );
  const error = $derived(
    asked && !leaving ? ws.auth.message || (ws.auth.status.message ?? "") : "",
  );

  // The button is off while ITS is asked, which drops the focus.
  let confirm = $state<HTMLElement | null>(null);
  $effect(() => {
    if (error) confirm?.focus();
  });

  /** The way out when ITS cannot end the session, or does not. */
  const wayOut = $derived(
    t("You can still remove your sign-in and saved data from this device."),
  );
  function run(command: "auth_logout" | "auth_forget_session") {
    asked = true;
    void ws.auth.action(command);
  }
</script>

{#snippet problem()}
  {#if ws.auth.offline}
    <Notice tone="danger">{serviceMessage(error)}</Notice>
  {:else}
    <Notice tone="danger">
      {serviceMessage(error)}
      {wayOut}
      {#snippet action()}
        <Button size="sm" onclick={() => run("auth_forget_session")}
          >{t("Clear saved sign-in")}</Button
        >
      {/snippet}
    </Notice>
  {/if}
{/snippet}

<Dialog
  bind:open={ws.logoutOpen}
  title={t("Log out of MIA++?")}
  description={ws.auth.offline
    ? `${t("MIA++ cannot reach ITS now to end your myITS session.")} ${wayOut}`
    : t(
        "Ends your myITS session and removes your sign-in and saved data from this device.",
      )}
  width="30rem"
  onclosed={() => (asked = leaving)}
  children={error ? problem : undefined}
>
  {#snippet footer()}
    <Button
      variant="ghost"
      disabled={leaving}
      onclick={() => (ws.logoutOpen = false)}>{t("Cancel")}</Button
    >
    <Button
      bind:ref={confirm}
      variant="danger"
      icon="sign-out"
      loading={leaving}
      disabled={ws.auth.busy}
      onclick={() =>
        run(ws.auth.offline ? "auth_forget_session" : "auth_logout")}
      >{leaving
        ? t("Logging out…")
        : ws.auth.offline
          ? t("Clear saved sign-in")
          : t("Log out")}</Button
    >
  {/snippet}
</Dialog>
