<script lang="ts">
  import { goto } from "$app/navigation";
  import { onMount } from "svelte";
  import { AuthSession } from "$lib/auth.svelte";
  import AppearanceMenu from "$lib/components/AppearanceMenu.svelte";
  import Brand from "$lib/components/Brand.svelte";
  import { registerCourses } from "$lib/components/course/courses.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import {
    createSampleEvents,
    eventTimestamp,
    formatDay,
    jakartaToday,
  } from "$lib/workspace/data";
  import { courseOf, longDate } from "$lib/workspace/format";
  import DayRibbon from "$lib/workspace/today/DayRibbon.svelte";
  import Departures from "$lib/workspace/today/Departures.svelte";

  const auth = new AuthSession();
  let navigationError = $state("");
  let now = $state(Date.now());

  onMount(() => {
    const stop = auth.mount();
    const timer = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      stop();
      clearInterval(timer);
    };
  });

  const today = $derived(jakartaToday(new Date(now)));
  const sample = $derived(createSampleEvents(today));
  const sampleToday = $derived.by(() => {
    const items = sample.filter((event) => event.date === today);
    // Weekends have no sample classes; show the next weekday instead.
    if (items.some((event) => event.kind === "class")) return items;
    const next = sample.find(
      (event) => event.kind === "class" && event.date > today,
    );
    return next ? sample.filter((event) => event.date === next.date) : items;
  });
  const previewDay = $derived(sampleToday[0]?.date ?? today);
  const next = $derived(
    sampleToday.find((event) => eventTimestamp(event) > now),
  );
  $effect.pre(() => registerCourses(sample.map(courseOf)));

  async function openDashboard() {
    navigationError = "";
    try {
      await goto("/dashboard", { replaceState: true });
    } catch {
      navigationError = "Could not open your workspace. Try again.";
    }
  }

  $effect(() => {
    if (auth.status.state === "signed_in") void openDashboard();
  });

  const status = $derived(
    navigationError ||
      auth.message ||
      auth.status.message ||
      (auth.status.state === "checking"
        ? "Checking for a saved sign-in…"
        : auth.status.state === "signing_in"
          ? "Finish signing in on the myITS page."
          : ""),
  );
  const failed = $derived(auth.status.state === "error" || !!navigationError);
  const sources = [
    {
      icon: "calendar-dots",
      name: "MIA",
      text: "Timetable, rooms, IPK and SKS",
    },
    { icon: "clipboard-text", name: "Classroom", text: "Assignment deadlines" },
    {
      icon: "graduation-cap",
      name: "Kemahasiswaan",
      text: "SKEM credits and applications",
    },
  ] as const;
</script>

<svelte:head>
  <title>Sign in · MIA++</title>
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
        Your classes, deadlines and record in one place.
      </h1>
      <p class="lede enter" style:--i={1}>
        Sign in once with myITS. MIA++ brings together what MIA, Classroom and
        Kemahasiswaan each show on their own.
      </p>

      <div class="actions enter" style:--i={2}>
        {#if auth.status.state === "signed_in"}
          <Button
            size="lg"
            variant="primary"
            iconRight="arrow-right"
            onclick={openDashboard}>Open your workspace</Button
          >
        {:else if !auth.native && auth.status.state === "signed_out"}
          <Button
            size="lg"
            variant="primary"
            href="/dashboard"
            iconRight="arrow-right">Explore the sample workspace</Button
          >
          <p class="hint">
            Signing in works in the MIA++ app. In a browser you can look around
            with sample data.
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
              ? "Waiting for myITS…"
              : auth.status.state === "checking"
                ? "Checking sign-in…"
                : "Sign in with myITS"}
          </Button>
          {#if auth.status.state === "signing_in"}
            <Button
              size="lg"
              variant="ghost"
              onclick={() => auth.action("auth_cancel_login")}>Cancel</Button
            >
          {:else if auth.status.state === "error" && auth.native}
            <Button
              size="lg"
              variant="ghost"
              onclick={() => auth.action("auth_forget_session")}
              >Clear saved sign-in</Button
            >
          {/if}
        {/if}
      </div>

      {#if status}
        <p class="status" class:failed role={failed ? "alert" : "status"}>
          {#if failed}<Icon
              name="warning-circle"
              weight="fill"
              size={16}
            />{:else}<Spinner size={14} />{/if}
          {status}
        </p>
      {/if}

      <ul
        class="sources enter"
        style:--i={3}
        aria-label="Where your data comes from"
      >
        {#each sources as source (source.name)}
          <li>
            <Icon name={source.icon} size={16} />
            <span><strong>{source.name}</strong> {source.text}</span>
          </li>
        {/each}
      </ul>
    </div>

    <footer class="foot">
      <p>
        An independent student project, not affiliated with ITS. Sign-in uses
        the official myITS page, and the session stays in your device's secure
        storage.
      </p>
    </footer>
  </main>

  <aside class="preview" aria-labelledby="preview-title">
    <div class="frame enter" style:--i={2}>
      <header class="frame-head">
        <div>
          <h2 id="preview-title">
            {previewDay === today
              ? "Today"
              : formatDay(previewDay, { weekday: "long" })}
          </h2>
          <p>{formatDay(previewDay, longDate)}</p>
        </div>
        <span class="sample">Sample data</span>
      </header>
      <div class="frame-body" inert>
        <div class="frame-ribbon">
          <DayRibbon
            events={sampleToday}
            {now}
            isToday={previewDay === today}
            onselect={() => {}}
          />
        </div>
        <Departures
          events={sampleToday}
          now={previewDay === today
            ? now
            : Date.parse(`${previewDay}T06:00:00+07:00`)}
          next={previewDay === today ? next : sampleToday[0]}
          label="Sample schedule"
          onselect={() => {}}
        />
      </div>
    </div>
  </aside>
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
    padding: var(--space-5) var(--space-10) var(--space-6);
  }
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .copy {
    display: grid;
    align-content: center;
    gap: var(--space-5);
    flex: 1;
    max-width: 28rem;
  }
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-2xl);
    font-weight: 400;
    line-height: 1.1;
    letter-spacing: -0.02em;
  }
  .lede {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-md);
    line-height: 1.55;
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
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    color: var(--fg);
    font-size: var(--text-sm);
  }
  .status.failed {
    background: var(--danger-soft);
  }
  .status.failed :global(.icon) {
    color: var(--danger);
  }
  .sources {
    display: grid;
    gap: var(--space-2);
    margin: var(--space-2) 0 0;
    padding: var(--space-4) 0 0;
    border-top: 1px solid var(--line);
    list-style: none;
  }
  .sources li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2-5, 0.625rem);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .sources li :global(.icon) {
    margin-top: 0.125rem;
    color: var(--fg);
  }
  .sources strong {
    color: var(--fg);
    font-weight: 500;
  }
  .foot p {
    max-width: 30rem;
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
    line-height: 1.6;
  }
  .preview {
    display: grid;
    place-items: center;
    padding: var(--space-10);
    border-left: 1px solid var(--line);
    background: var(--bg-sidebar);
  }
  .frame {
    width: min(100%, 44rem);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    overflow: hidden;
  }
  .frame-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5) var(--space-3);
  }
  .frame-head h2 {
    margin: 0;
    font-size: var(--text-md);
  }
  .frame-head p {
    margin: var(--space-0-5) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .sample {
    padding: 0.1875rem 0.4375rem;
    border-radius: var(--radius-xs);
    background: var(--hover);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .frame-ribbon {
    padding: var(--space-1) var(--space-2) var(--space-5);
    border-bottom: 1px solid var(--line);
  }
  .frame :global(.board) {
    padding: var(--space-2) var(--space-2) var(--space-2);
  }
  @media (max-width: 63.99rem) {
    .login {
      grid-template-columns: minmax(0, 1fr);
    }
    .access {
      min-height: auto;
      padding: var(--space-4) var(--space-5) var(--space-6);
      gap: var(--space-6);
    }
    .copy {
      max-width: 34rem;
    }
    .preview {
      padding: var(--space-5);
      border-left: 0;
      border-top: 1px solid var(--line);
    }
  }
</style>
