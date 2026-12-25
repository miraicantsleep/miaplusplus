<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { page } from "$app/state";
  import AppearanceMenu from "$lib/components/AppearanceMenu.svelte";
  import Brand from "$lib/components/Brand.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";

  const missing = $derived(page.status === 404);
</script>

<svelte:head>
  <title
    >{missing ? t("Page not found") : t("Something went wrong")} · MIA++</title
  >
</svelte:head>

<div class="error">
  <header>
    <a class="tap" href="/dashboard" aria-label={t("MIA++, go to Today")}
      ><Brand /></a
    >
    <AppearanceMenu />
  </header>
  <main>
    <span class="art"
      ><Icon
        name={missing ? "magnifying-glass" : "warning"}
        weight="duotone"
        size={48}
      /></span
    >
    <h1>
      {missing ? t("This page does not exist") : t("This page could not load")}
    </h1>
    <p class="text">
      {missing
        ? t("The address may be mistyped or from an older version of MIA++.")
        : serviceMessage(page.error?.message ?? "") ||
          t(
            "Something went wrong while opening this page. Go back and try again.",
          )}
    </p>
    <div class="actions">
      <Button size="lg" variant="primary" href="/dashboard" icon="sun-horizon"
        >{t("Go to Today")}</Button
      >
      <Button size="lg" variant="ghost" href="/login"
        >{t("Sign-in screen")}</Button
      >
    </div>
    <p class="code num">{t("Error {status}", { status: page.status })}</p>
  </main>
</div>

<style>
  .error {
    display: flex;
    flex-direction: column;
    min-height: 100dvh;
  }
  /* Phones draw under the status bar; the inset is 0 elsewhere. */
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: calc(var(--space-3) + env(safe-area-inset-top)) var(--page-gutter)
      var(--space-3);
    /* The button is wider than its icon, which still ends on the page's
       edge. */
    padding-inline-end: calc(
      var(--page-gutter) - (var(--control-md) - 1.25rem) / 2
    );
  }
  /* A flex box, not a line box, so the mark centres with the menu button
     instead of sitting on the text baseline above it. */
  header > a {
    display: flex;
    align-items: center;
    min-height: var(--control-md);
    border-radius: var(--radius-sm);
  }
  main {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: var(--space-2);
    flex: 1;
    padding: var(--space-6) var(--page-gutter) 20dvh;
    text-align: center;
  }
  .art {
    margin-bottom: var(--space-2);
    color: var(--fg-muted);
  }
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.015em;
  }
  /* Centred lines read best evened out, with no word stranded below. */
  .text {
    max-width: 42ch;
    margin: 0;
    color: var(--fg-muted);
    text-wrap: balance;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
    margin-top: var(--space-4);
  }
  .code {
    margin: var(--space-4) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
</style>
