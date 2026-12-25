<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { goto } from "$app/navigation";
  import { onMount } from "svelte";
  import { AuthSession } from "$lib/auth.svelte";
  import { openExternalUrl } from "$lib/open-url";
  import AppearanceMenu from "$lib/components/AppearanceMenu.svelte";
  import Brand from "$lib/components/Brand.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";

  const auth = new AuthSession();
  /** theme-init.js sets the theme before first paint, so it is known here. */
  const initialTheme =
    document.documentElement.dataset.theme === "dark" ? "dark" : "light";
  let navigationError = $state("");

  onMount(() => auth.mount());

  function openLink(event: MouseEvent, url: string) {
    if (!auth.native) return;
    event.preventDefault();
    void openExternalUrl(url).catch(() => {});
  }

  const photos = $derived([
    {
      theme: "light",
      src: "/images/campus-research-center-2000.webp",
      srcset:
        "/images/campus-research-center-1000.webp 1000w, /images/campus-research-center-2000.webp 2000w",
      width: 2000,
      height: 1321,
      // Cropped to fill a full-height column, so as wide as its height
      // times the photo's shape when that beats the column's width.
      sizes: "(max-width: 63.99rem) 100vw, max(calc(100vw - 34rem), 152vh)",
      alt: t("The ITS Research Center Building under a blue sky"),
      title: "ITS Research Center Building",
      source:
        "https://www.its.ac.id/drpm/direktorat-riset-dan-pengabdian-kepada-masyarakat-2/its-research-center-building-4/",
      author: null,
      license: null,
      licenseUrl: null,
    },
    {
      theme: "dark",
      src: "/images/campus-library-night.webp",
      srcset:
        "/images/campus-library-night-900.webp 900w, /images/campus-library-night.webp 1800w",
      width: 1800,
      height: 1048,
      sizes: "(max-width: 63.99rem) 100vw, max(calc(100vw - 34rem), 172vh)",
      alt: t("The ITS library in Sukolilo, Surabaya, lit up at night"),
      title: "ITS Library",
      source: "https://commons.wikimedia.org/wiki/File:ITS_Library.jpg",
      author: "Institut Teknologi Sepuluh Nopember",
      license: "CC BY-SA 4.0",
      licenseUrl: "https://creativecommons.org/licenses/by-sa/4.0/",
    },
  ] as const);

  async function openDashboard() {
    navigationError = "";
    try {
      await goto("/dashboard", { replaceState: true });
    } catch {
      navigationError = t("Could not open your workspace. Try again.");
    }
  }

  $effect(() => {
    if (auth.status.state === "signed_in") void openDashboard();
  });

  const status = $derived(
    navigationError ||
      serviceMessage(auth.message || auth.status.message || "") ||
      (auth.status.state === "checking"
        ? t("Checking for a saved sign-in…")
        : auth.status.state === "signing_in"
          ? t("Finish signing in on the myITS page.")
          : ""),
  );
  const failed = $derived(auth.status.state === "error" || !!navigationError);
  /** A spinner only while something is actually in progress. */
  const working = $derived(!failed && auth.busy);
  const sources = $derived([
    {
      icon: "calendar-dots",
      name: "MIA",
      text: t("Timetable, presensi and grades"),
    },
    {
      icon: "clipboard-text",
      name: "Classroom",
      text: t("Deadlines and materials"),
    },
    {
      icon: "graduation-cap",
      name: "Kemahasiswaan",
      text: t("SKEM credits and applications"),
    },
  ] as const);
</script>

<svelte:head>
  <title>{t("Sign in · MIA++")}</title>
  <meta
    name="description"
    content="Sign in to MIA++ with your myITS account."
  />
</svelte:head>

<div class="login">
  <main class="access">
    <header class="bar">
      <Brand />
      <AppearanceMenu />
    </header>

    <div class="copy">
      <h1 class="enter" style:--i={0}>
        {t("Your classes, deadlines and record in one place.")}
      </h1>

      <div class="actions enter" style:--i={1}>
        {#if auth.status.state === "signed_in"}
          <Button
            size="lg"
            variant="primary"
            iconRight="arrow-right"
            onclick={openDashboard}>{t("Open your workspace")}</Button
          >
        {:else if !auth.native && auth.status.state === "signed_out"}
          <Button
            size="lg"
            variant="primary"
            href="/dashboard"
            iconRight="arrow-right">{t("Explore the sample workspace")}</Button
          >
          <p class="hint">
            {t(
              "Browser preview uses sample data. Use the MIA++ app to sign in.",
            )}
          </p>
        {:else}
          <Button
            size="lg"
            variant="primary"
            loading={auth.busy}
            disabled={auth.busy}
            onclick={() => auth.action("auth_start_login")}
          >
            {auth.status.state === "signing_in"
              ? t("Waiting for myITS…")
              : auth.status.state === "checking"
                ? t("Checking sign-in…")
                : t("Sign in with myITS")}
          </Button>
          {#if auth.status.state === "signing_in"}
            <Button
              size="lg"
              variant="ghost"
              onclick={() => auth.action("auth_cancel_login")}
              >{t("Cancel")}</Button
            >
          {:else if auth.status.state === "error" && auth.native}
            <Button
              size="lg"
              variant="ghost"
              onclick={() => auth.action("auth_forget_session")}
              >{t("Clear saved sign-in")}</Button
            >
          {/if}
        {/if}
      </div>

      {#if status}
        <p class="status" class:failed role={failed ? "alert" : "status"}>
          {#if failed}<Icon
              name="warning-circle"
              weight="fill"
              size={20}
            />{:else if working}<Spinner size={20} />{:else}<Icon
              name="info"
              size={20}
            />{/if}
          <span>{status}</span>
        </p>
      {/if}

      <ul
        class="sources icons enter"
        style:--i={2}
        aria-label={t("Where your data comes from")}
      >
        {#each sources as source (source.name)}
          <li>
            <span class="row-lead"><Icon name={source.icon} size={24} /></span>
            <span class="row-main">
              <span class="row-title">{source.name}</span>
              <span class="row-sub">{source.text}</span>
            </span>
          </li>
        {/each}
      </ul>
    </div>

    <footer class="foot">
      <p>{t("Independent student project, not affiliated with ITS.")}</p>
    </footer>
  </main>

  <!-- The campus, set in the app's graphite: the research tower by day,
       the library by night. The theme on screen loads its photo at once;
       the other waits, hidden, until the theme changes. -->
  <figure class="campus">
    {#each photos as photo (photo.theme)}
      <img
        class={photo.theme}
        src={photo.src}
        srcset={photo.srcset}
        sizes={photo.sizes}
        alt={photo.alt}
        width={photo.width}
        height={photo.height}
        loading={photo.theme === initialTheme ? "eager" : "lazy"}
        fetchpriority={photo.theme === initialTheme ? "high" : "low"}
        decoding="async"
      />
    {/each}
    <figcaption>
      <span class="place">{t("ITS Sukolilo, Surabaya")}</span>
      {#each photos as photo (photo.theme)}
        <span class="credit {photo.theme}"
          ><a
            href={photo.source}
            target="_blank"
            rel="noopener noreferrer"
            onclick={(event) => openLink(event, photo.source)}>{photo.title}</a
          >
          {#if photo.author}
            {t("by")}
            {photo.author},
          {/if}
          {#if photo.licenseUrl}
            <a
              href={photo.licenseUrl}
              target="_blank"
              rel="noopener noreferrer"
              onclick={(event) => openLink(event, photo.licenseUrl!)}
              >{photo.license}</a
            >
          {/if}</span
        >
      {/each}
    </figcaption>
  </figure>
</div>

<style>
  .login {
    display: grid;
    grid-template-columns: minmax(22rem, 34rem) minmax(0, 1fr);
    min-height: 100dvh;
  }
  .access {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    /* Phones draw under the status bar; the insets are 0 elsewhere. */
    padding: calc(var(--space-5) + env(safe-area-inset-top)) var(--space-10)
      var(--space-6);
  }
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    /* The button is wider than its icon, which still ends on the edge of
       the column. */
    margin-inline-end: calc((1.25rem - var(--control-md)) / 2);
  }
  .copy {
    display: grid;
    align-content: center;
    gap: var(--space-6);
    flex: 1;
  }
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-2xl);
    font-weight: 400;
    line-height: 1.1;
    letter-spacing: -0.02em;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .hint {
    flex-basis: 100%;
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .status {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    font-size: var(--text-sm);
  }
  .status > :global(.icon) {
    flex: none;
  }
  .status.failed {
    background: var(--danger-soft);
  }
  .status.failed > :global(.icon) {
    color: var(--danger);
  }
  /* Each source is set like a row of the app's lists. */
  .sources {
    margin: var(--space-2) 0 0;
    padding: 0;
    border-bottom: 1px solid var(--line);
    list-style: none;
  }
  .sources li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-block: var(--space-3);
    border-top: 1px solid var(--line);
  }
  .foot p {
    max-width: 30rem;
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
    line-height: 1.6;
  }
  .campus {
    position: relative;
    margin: 0;
    overflow: hidden;
    border-left: 1px solid var(--line);
    background: var(--bg-sidebar);
  }
  .campus img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 35%;
    /* Daylight, pulled toward the graphite palette. */
    filter: saturate(0.55) contrast(1.02) brightness(1.02);
  }
  /* A wash in the page's own tones: graphite tint over the sky, and a
     fade into the sign-in column so the photo meets it without a seam. */
  .campus::before,
  .campus::after {
    content: "";
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  .campus::before {
    background: var(--photo-wash);
    mix-blend-mode: var(--photo-wash-blend);
  }
  /* Only what the caption needs to stay legible over the photo. */
  .campus::after {
    background: linear-gradient(
      to top,
      color-mix(in oklch, var(--bg) 92%, transparent),
      transparent 40%
    );
  }
  .campus .dark {
    display: none;
  }
  :global(:root[data-theme="dark"]) .campus .light {
    display: none;
  }
  :global(:root[data-theme="dark"]) .campus .dark {
    display: revert;
  }
  :global(:root[data-theme="dark"]) .campus img.dark {
    display: block;
    object-position: 50% 50%;
    /* The library's amber floodlights, cooled into the graphite palette. */
    filter: grayscale(0.85) brightness(0.85) contrast(1.08);
  }
  figcaption {
    position: absolute;
    z-index: 1;
    inset: auto var(--space-6)
      calc(var(--space-5) + env(safe-area-inset-bottom));
    display: grid;
    gap: var(--space-0-5);
    color: var(--fg);
    font-size: var(--text-xs);
  }
  .place {
    font-size: var(--text-sm);
    font-weight: 500;
  }
  /* Over a photo, muted grey can dip below 4.5:1, so the credit is ink. */
  .credit {
    color: var(--fg);
  }
  .credit a {
    color: inherit;
    white-space: nowrap;
    text-decoration: underline;
    text-decoration-color: var(--line-strong, var(--line));
    text-underline-offset: 0.15em;
    transition: text-decoration-color var(--dur-1) var(--ease-out);
  }
  .credit a:hover {
    color: var(--fg);
    text-decoration-color: currentColor;
  }
  @media (max-width: 63.99rem) {
    .login {
      grid-template-columns: minmax(0, 1fr);
    }
    .access {
      padding: calc(var(--space-3) + env(safe-area-inset-top))
        var(--page-gutter) var(--space-6);
      gap: var(--space-6);
    }
    .copy {
      max-width: 34rem;
    }
    /* Stacked: a band of the campus under the sign-in column. */
    .campus {
      min-height: 18rem;
      border-left: 0;
      border-top: 1px solid var(--line);
    }
    figcaption {
      inset-inline: var(--page-gutter);
    }
    /* The library is wide and its lit sign sits low: end the photo above
       the caption so the two never overlap. */
    :global(:root[data-theme="dark"]) .campus img.dark {
      height: calc(100% - 4.5rem);
    }
  }
  @media (max-width: 47.99rem) {
    h1 {
      font-size: var(--text-xl);
      line-height: 1.15;
    }
    /* The way in runs the width of the screen, under the thumb. */
    .actions > :global(.btn) {
      flex: 1 1 100%;
    }
    /* The credit takes a line more here. */
    :global(:root[data-theme="dark"]) .campus img.dark {
      height: calc(100% - 6rem);
    }
  }
</style>
