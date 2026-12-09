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

<div class="error-page">
  <header>
    <a href="/dashboard" aria-label={t("MIA++, go to Today")}><Brand /></a>
    <AppearanceMenu />
  </header>
  <main>
    <span class="art"
      ><Icon
        name={missing ? "magnifying-glass" : "warning"}
        weight="duotone"
        size={40}
      /></span
    >
    <p class="code num">{page.status}</p>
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
      <Button variant="primary" href="/dashboard" icon="sun-horizon"
        >{t("Go to Today")}</Button
      >
      <Button variant="ghost" href="/login">{t("Sign-in screen")}</Button>
    </div>
  </main>
</div>

<style>
  .error-page {
    display: flex;
    flex-direction: column;
    min-height: 100dvh;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-4) var(--space-5);
  }
  /* A flex box, not a line box, so the mark centres with the menu button
     instead of sitting on the text baseline above it. */
  header > a {
    display: flex;
    align-items: center;
    border-radius: var(--radius-sm);
  }
  main {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: var(--space-2);
    flex: 1;
    padding: var(--space-6) var(--space-5) 20dvh;
    text-align: center;
  }
  .art {
    margin-bottom: var(--space-2);
    color: var(--fg-muted);
  }
  .code {
    margin: 0;
    color: var(--fg-muted);
    font: 500 var(--text-xs) / 1 var(--font-mono);
  }
  h1 {
    margin: 0;
    font-size: var(--text-lg);
  }
  /* Centred lines read best evened out, with no word stranded below. */
  .text {
    max-width: 40ch;
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
    text-wrap: balance;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
    margin-top: var(--space-4);
  }
</style>
