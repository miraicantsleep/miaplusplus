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
  import { getWorkspace } from "../workspace.svelte";
  import {
    alreadyCheckedInError,
    checkInModes,
    cleanCode,
    friendlyCheckInError,
    liveTitle,
    modeLabels,
    openForCheckIn,
    startedAt,
    type CheckInMode,
  } from "./checkin";
  import {
    currentPosition,
    locationMessages,
    type LocationProblem,
    type Position,
  } from "./location";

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

  const ready = $derived(code.length === 6 && !!position && !sending);

  async function locate() {
    locating = true;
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
      } else if (!position) void locate();
    });
    void tick().then(() => setTimeout(() => input?.focus(), 30));
  });

  // The class can close or be checked in elsewhere while this is open.
  $effect(() => {
    if (ws.checkInOpen && !sending && !openForCheckIn(live))
      ws.checkInOpen = false;
  });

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
      const resolved =
        typeof reason === "string"
          ? friendlyCheckInError(reason)
          : "MIA could not be reached. Check your connection and try again.";
      if (alreadyCheckedInError(resolved)) {
        ws.checkInOpen = false;
        toast.info(serviceMessage(resolved));
        return;
      }
      error = resolved;
      await tick();
      input?.select();
    } finally {
      sending = false;
    }
  }
</script>

<Dialog bind:open={ws.checkInOpen} title={t("Check in")} width="26rem">
  {#if live}
    <form id="check-in" class="form" onsubmit={submit} novalidate>
      <div class="course">
        <!-- The Indonesian name is the course's identity everywhere else,
             so its code and colour match the rest of the app. -->
        <CourseTag name={live.nama_mk || title} />
        <div class="names">
          <p class="name">{title}</p>
          <p class="meta num">
            {[
              live.kode_mk,
              started ? t("Started {time}", { time: started }) : "",
              modes.length === 1 ? t(modeLabels[modes[0]]) : "",
            ]
              .filter(Boolean)
              .join(" · ")}
          </p>
        </div>
      </div>

      <div class="field">
        <label for="check-in-code">{t("Attendance code")}</label>
        <input
          bind:this={input}
          id="check-in-code"
          class="code num"
          value={code}
          {oninput}
          inputmode="numeric"
          autocomplete="one-time-code"
          pattern="[0-9]*"
          maxlength="6"
          spellcheck="false"
          placeholder="······"
          aria-describedby="check-in-hint"
          aria-invalid={error ? "true" : undefined}
          disabled={sending}
        />
        <p id="check-in-hint" class="hint">
          {t("6-digit code from your lecturer")}
        </p>
      </div>

      {#if modes.length > 1}
        <div class="field">
          <span class="label" id="check-in-mode">{t("Attending")}</span>
          <Segmented
            bind:value={mode}
            options={modes.map((value) => ({
              value,
              label: t(modeLabels[value]),
            }))}
            label={t("Attending")}
            size="sm"
          />
        </div>
      {/if}

      <div class={["where", problem && "bad"]} aria-live="polite">
        {#if locating}
          <Spinner size={14} />
          <span>{t("Finding your location…")}</span>
        {:else if position}
          <Icon name="map-pin" size={14} />
          <span
            >{t("Location shared with MIA")}
            {#if approximate}
              · {t("Approximate — turn on Wi-Fi for better accuracy.")}
            {/if}</span
          >
        {:else if problem}
          <Icon name="warning-circle" size={14} />
          <span
            >{problemDetail
              ? serviceMessage(problemDetail)
              : t(locationMessages[problem])}</span
          >
          <Button size="sm" variant="ghost" onclick={locate}
            >{t("Try again")}</Button
          >
        {/if}
      </div>

      {#if error}
        <Notice tone="danger" live>{serviceMessage(error)}</Notice>
      {/if}
    </form>
  {/if}

  {#snippet footer()}
    {#if problem && !ws.demo}
      <Button
        variant="ghost"
        iconRight="arrow-square-out"
        href={presensiUrl}
        onclick={(event: MouseEvent) => ws.openExternal(event, presensiUrl)}
        >{t("Open MIA")}</Button
      >
    {/if}
    <span class="spacer"></span>
    <Button variant="ghost" onclick={() => (ws.checkInOpen = false)}
      >{t("Cancel")}</Button
    >
    <Button
      variant="primary"
      type="submit"
      form="check-in"
      icon="user-check"
      loading={sending}
      disabled={!ready}>{t("Check in")}</Button
    >
  {/snippet}
</Dialog>

<style>
  .form {
    display: grid;
    gap: var(--space-4);
  }
  .course {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
  }
  .course :global(.tag) {
    margin-top: var(--space-0-5);
  }
  .names {
    min-width: 0;
  }
  .name {
    margin: 0;
    font-size: var(--text-base);
    font-weight: 600;
    line-height: 1.3;
  }
  .meta {
    margin: var(--space-0-5) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .field {
    display: grid;
    gap: var(--space-1-5);
  }
  .field label,
  .label {
    font-size: var(--text-sm);
    font-weight: 500;
  }
  /* One field, read as six slots: wide tracking on fixed-width digits. */
  .code {
    width: 100%;
    height: 3.25rem;
    padding: 0 var(--space-4);
    border: 1px solid var(--control-edge);
    border-radius: var(--radius-md);
    background: var(--surface);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: var(--text-2xl);
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.4em;
    text-align: center;
    caret-color: var(--accent);
    transition:
      border-color var(--dur-1) var(--ease-out),
      box-shadow var(--dur-1) var(--ease-out);
  }
  .code::placeholder {
    color: var(--fg-faint);
  }
  .code:hover:not(:disabled) {
    border-color: var(--line-strong);
  }
  /* The transparent outline turns solid in forced colours, where the
     border colour and the shadow below are dropped. */
  .code:focus-visible {
    outline: 2px solid transparent;
    outline-offset: 2px;
    border-color: var(--ring);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .code[aria-invalid="true"] {
    border-color: var(--danger);
  }
  .code:disabled {
    opacity: 0.6;
  }
  .hint {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .where {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1-5) var(--space-2);
    min-height: 1.75rem;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .where span {
    flex: 1;
    min-width: 12rem;
  }
  .where.bad {
    color: var(--danger);
  }
  .spacer {
    flex: 1;
  }
</style>
