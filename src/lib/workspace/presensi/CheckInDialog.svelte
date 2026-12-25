<script lang="ts">
  import { locale, serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { tick, untrack } from "svelte";
  import { toast } from "svelte-sonner";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import { errorMessage } from "$lib/errors";
  import { getWorkspace } from "../workspace.svelte";
  import {
    checkInModes,
    checkInReasons,
    cleanCode,
    liveTitle,
    modeLabels,
    openForCheckIn,
    startedAt,
    type CheckInMode,
  } from "./checkin";
  import {
    approximateHint,
    currentPosition,
    locationMessages,
    type LocationProblem,
    type Position,
  } from "./location";

  /**
   * The lecturer's code, typed in class, often on a phone and with seconds
   * left. One field and one button; everything else only says how it stands.
   */
  const ws = getWorkspace();
  const presensiUrl = "https://mia.its.ac.id/presensi";

  const live = $derived(ws.live);
  const title = $derived(live ? liveTitle(live, locale.language, true) : "");
  const modes = $derived(checkInModes(live?.jenis_tm ?? null));
  const started = $derived(live ? startedAt(live) : null);

  let code = $state("");
  let mode = $state<CheckInMode>("L");
  let position = $state<Position | null>(null);
  let approximate = $state(false);
  let locating = $state(false);
  let problem = $state<LocationProblem | null>(null);
  let problemDetail = $state("");
  let sending = $state(false);
  let error = $state("");
  let input = $state<HTMLInputElement | null>(null);
  let where = $state<HTMLElement | null>(null);

  const ready = $derived(code.length === 6 && !!position && !sending);

  /** Only a place found for this try goes out: the last one can be from
   *  another class, days ago. */
  async function locate() {
    locating = true;
    position = null;
    problem = null;
    problemDetail = "";
    const result = await currentPosition();
    locating = false;
    if (result.ok) {
      position = result.position;
      approximate = result.approximate;
    } else {
      problem = result.problem;
      problemDetail = result.detail ?? "";
    }
  }

  /** The button is gone while the search runs, so the field takes the focus
   *  it would lose to the dialog's cross. */
  function retry() {
    input?.focus();
    void locate();
  }

  // Each opening starts clean, finds the location and puts the caret in
  // the code field.
  $effect(() => {
    if (!ws.checkInOpen) return;
    untrack(() => {
      code = "";
      error = "";
      sending = false;
      mode = modes[0];
      if (ws.demo) {
        position = { latitude: -7.2819, longitude: 112.7953 };
        approximate = false;
      } else if (!locating) void locate();
    });
    void tick().then(() => setTimeout(() => input?.focus(), 30));
  });

  // The class can close or be checked in elsewhere while this is open.
  $effect(() => {
    if (ws.checkInOpen && !sending && !openForCheckIn(live))
      ws.checkInOpen = false;
  });

  // With the code in, only the location can hold the button back, so it
  // comes into view above a phone's keyboard.
  $effect(() => {
    if (code.length === 6 && (locating || problem))
      where?.scrollIntoView({ block: "nearest" });
  });

  /** Keeps six digits of what is typed or pasted. The field has no length
   *  limit, which would cut a pasted "482 913" before its space is out. */
  function oninput(event: Event & { currentTarget: HTMLInputElement }) {
    code = cleanCode(event.currentTarget.value);
    event.currentTarget.value = code;
    error = "";
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!ready || !position) return;
    sending = true;
    error = "";
    const name = title;
    try {
      await ws.checkIn(code, mode, position);
      ws.checkInOpen = false;
      toast.success(t("Checked in to {name}", { name }));
    } catch (reason) {
      const message = errorMessage(
        reason,
        "MIA could not be reached. Check your connection and try again.",
      );
      if (message === checkInReasons.already) {
        ws.checkInOpen = false;
        toast.info(serviceMessage(message));
        return;
      }
      error = message;
      // By the next try the student may have moved, or be found better.
      if (message === checkInReasons.outside && !ws.demo) void locate();
    } finally {
      sending = false;
    }
    if (!error) return;
    // The field is off while the code is on its way, so it takes the focus
    // back only now: the next digit typed replaces the wrong code.
    await tick();
    input?.focus();
    input?.select();
  }
</script>

<Dialog bind:open={ws.checkInOpen} title={t("Check in")} width="28rem">
  {#if live}
    <form id="check-in" onsubmit={submit} novalidate>
      <div class="line class">
        <!-- The Indonesian name is the course's identity everywhere else,
             so its code and colour match the rest of the app. -->
        <span class="row-lead"><CourseTag name={live.nama_mk || title} /></span>
        <div class="row-main">
          <p class="name">{title}</p>
          <p class="row-sub facts num">
            {#if live.kode_mk}<span>{live.kode_mk}</span>{/if}
            {#if started}
              <span>{t("Started {time}", { time: started })}</span>
            {/if}
            {#if modes.length === 1}
              <span>{t(modeLabels[modes[0]])}</span>
            {/if}
          </p>
        </div>
      </div>

      <div class="field">
        <label for="check-in-code">{t("6-digit code from your lecturer")}</label
        >
        <input
          bind:this={input}
          id="check-in-code"
          class="code num"
          value={code}
          {oninput}
          inputmode="numeric"
          enterkeyhint="go"
          autocomplete="one-time-code"
          pattern="[0-9]*"
          spellcheck="false"
          aria-describedby={error ? "check-in-error" : undefined}
          aria-invalid={error ? "true" : undefined}
          disabled={sending}
        />
        {#if error}
          <div id="check-in-error">
            <Notice tone="danger" live>{serviceMessage(error)}</Notice>
          </div>
        {/if}
      </div>

      {#if modes.length > 1}
        <div class="mode">
          <Segmented
            bind:value={mode}
            options={modes.map((value) => ({
              value,
              label: t(modeLabels[value]),
            }))}
            label={t("Attending")}
          />
        </div>
      {/if}

      <div bind:this={where} class="where" aria-live="polite">
        {#if locating}
          <div class="line">
            <span class="row-lead"><Spinner size={24} /></span>
            <p class="row-main">{t("Finding your location…")}</p>
          </div>
        {:else if position}
          <div class="line">
            <span class="row-lead"><Icon name="map-pin" size={24} /></span>
            <p class="row-main">
              {t("Location found. It goes to MIA when you check in.")}
              {#if approximate}
                <span class="row-sub">{t(approximateHint)}</span>
              {/if}
            </p>
          </div>
        {:else if problem}
          <div class="line bad">
            <span class="row-lead"
              ><Icon name="warning-circle" size={24} /></span
            >
            <div class="row-main">
              <p>
                {problemDetail
                  ? serviceMessage(problemDetail)
                  : t(locationMessages[problem])}
              </p>
              <div class="fixes">
                <Button onclick={retry}>{t("Try again")}</Button>
                {#if !ws.demo}
                  <Button
                    variant="ghost"
                    iconRight="arrow-square-out"
                    href={presensiUrl}
                    onclick={(event: MouseEvent) =>
                      ws.openExternal(event, presensiUrl)}
                    >{t("Open MIA")}</Button
                  >
                {/if}
              </div>
            </div>
          </div>
        {/if}
      </div>
    </form>
  {/if}

  {#snippet footer()}
    <Button
      size="lg"
      variant="primary"
      class="check-in-submit"
      type="submit"
      form="check-in"
      icon="user-check"
      loading={sending}
      disabled={!ready}>{t("Check in")}</Button
    >
  {/snippet}
</Dialog>

<style>
  form {
    display: grid;
    gap: var(--space-5);
  }
  p {
    margin: 0;
  }
  /* The class and the location keep to the two lines of every row. */
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  /* The tag is as tall as a line of the name, so it stays on the first. */
  .class {
    align-items: flex-start;
  }
  .name {
    font-family: var(--font-display);
    font-size: var(--text-lg);
    line-height: 1.2;
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
    text-wrap: balance;
  }
  .field {
    display: grid;
    gap: var(--space-2);
  }
  label {
    font-weight: 500;
  }
  /* One field, read as six slots: digits of one width, a line under each,
     and the first digit already where it stays. */
  .code {
    --track: 0.4em;
    --digits: calc(6 * 0.6em + 5 * var(--track));
    width: 100%;
    height: 4.5rem;
    padding: 0 0 0 calc(50% - var(--digits) / 2 - 1px);
    border: 1px solid var(--control-edge);
    border-radius: var(--radius-md);
    background: repeating-linear-gradient(
        to right,
        var(--line-strong) 0 0.6em,
        transparent 0.6em calc(0.6em + var(--track))
      )
      center bottom var(--space-3) / var(--digits) 2px no-repeat var(--surface);
    color: var(--fg);
    font: 500 var(--text-2xl) / 1 var(--font-sans);
    font-variant-numeric: tabular-nums;
    letter-spacing: var(--track);
    caret-color: var(--accent);
    scroll-margin-block: var(--space-10) var(--space-3);
    transition:
      border-color var(--dur-1) var(--ease-out),
      box-shadow var(--dur-1) var(--ease-out);
  }
  .code:hover:not(:disabled) {
    border-color: var(--fg-faint);
  }
  /* The transparent outline turns solid in forced colours, where the
     border colour and the shadow below are dropped. */
  .code:focus-visible {
    outline: 2px solid transparent;
    outline-offset: 2px;
    border-color: var(--ring);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  /* Room for the message under it when a phone's keyboard is up. */
  .code[aria-invalid="true"] {
    border-color: var(--danger);
    scroll-margin-bottom: 6rem;
  }
  .code:disabled {
    opacity: 0.6;
  }
  .mode :global(.segmented) {
    display: flex;
  }
  .mode :global(button) {
    flex: 1;
  }
  .where {
    color: var(--fg-muted);
    font-size: var(--text-sm);
    scroll-margin-bottom: var(--space-5);
  }
  .bad {
    align-items: flex-start;
    color: var(--fg);
  }
  .bad .row-lead {
    color: var(--danger);
  }
  .fixes {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  :global(.ui-dialog .dialog-footer > .check-in-submit) {
    flex: 1;
  }
</style>
