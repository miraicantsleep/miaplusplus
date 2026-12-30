<script lang="ts">
  import {
    languages,
    locale,
    serviceMessage,
    t,
  } from "$lib/i18n/locale.svelte";
  import { DropdownMenu } from "bits-ui";
  import { goto } from "$app/navigation";
  import { appNames } from "$lib/auth.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import Sheet from "$lib/components/ui/Sheet.svelte";
  import LanguageOptions from "$lib/components/LanguageOptions.svelte";
  import UpdateMenuItem from "$lib/updates/UpdateMenuItem.svelte";
  import { updates } from "$lib/updates/updates.svelte";
  import { theme, themeOptions } from "$lib/styles/theme.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { notifications } from "../notify/notifications.svelte";
  import { phoneCalendar } from "../calendar/phone.svelte";
  import { tray } from "../tray.svelte";
  import { android } from "$lib/platform";

  const notifyOptions = $derived([
    { name: "enabled", label: t("Show notifications"), icon: "bell" },
    {
      name: "classes",
      label: t("Classes and check-in"),
      icon: "chalkboard-teacher",
    },
    {
      name: "deadlines",
      label: t("Deadlines due soon"),
      icon: "clock-countdown",
    },
    {
      name: "materials",
      label: t("New materials"),
      icon: "books",
    },
    // Android only: a few times a day while closed, it reads new deadlines
    // and materials, so reminders stay current without opening the app.
    ...(android
      ? ([
          {
            name: "background",
            label: t("Look for changes in the background"),
            icon: "arrows-clockwise",
          },
        ] as const)
      : []),
  ] as const);

  let {
    collapsed = false,
    compact = false,
  }: {
    collapsed?: boolean;
    /** Avatar only, for the phone header. */
    compact?: boolean;
  } = $props();
  const ws = getWorkspace();

  const name = $derived(
    ws.demo
      ? t("Sample student")
      : ws.auth.status.name?.trim() ||
          ws.auth.status.username ||
          t("ITS account"),
  );
  const initials = $derived(
    name
      .split(/\s+/)
      .slice(0, 2)
      .map((part) => part[0]?.toUpperCase() ?? "")
      .join(""),
  );
  /** Connections show only when one is not connected: all-well is the normal
   *  state and needs no list of green dots. */
  const troubled = $derived(
    !ws.demo && ws.auth.status.apps.some((app) => app.state !== "connected"),
  );
  const stateLabel = $derived({
    connected: t("Connected"),
    checking: t("Connecting"),
    failed: ws.auth.offline ? t("Offline") : t("Needs attention"),
  } as const);
  const reconnectLabel = $derived(
    ws.auth.offline ? t("Try again") : t("Reconnect services"),
  );
  const themeSegments = $derived(
    themeOptions.map((option) => ({
      value: option.value,
      label: t(option.label),
      icon: option.icon,
    })),
  );
  const languageSegments = $derived(
    languages.map((option) => ({
      value: option.value,
      label: option.name,
    })),
  );
</script>

{#if compact}
  <button
    type="button"
    class="account icon-only tap"
    aria-label={t("Account and settings for {name}", { name })}
    aria-expanded={ws.accountOpen}
    onclick={() => (ws.accountOpen = true)}
  >
    <span class="avatar" aria-hidden="true">{initials}</span>
    {#if ws.failedApps.length}<span class="alert" aria-hidden="true"
      ></span>{/if}
  </button>

  <Sheet bind:open={ws.accountOpen} title={name}>
    {#snippet header()}
      <span class="owner">
        <span class="row-lead" aria-hidden="true"
          ><span class="avatar">{initials}</span></span
        >
        {ws.demo
          ? t("Sample workspace in your browser")
          : ws.auth.status.username || t("Signed in with myITS")}
      </span>
    {/snippet}

    <div class="groups">
      {#if troubled}
        <section>
          <h3 class="band">{t("Connections")}</h3>
          <ul>
            {#each ws.auth.status.apps as app (app.app)}
              <li class="row">
                <span class="row-lead"
                  ><span class={["state-dot", app.state]} aria-hidden="true"
                  ></span></span
                >
                <span class="row-main">
                  <span>{appNames[app.app]}</span>
                  <span class="row-sub"
                    >{app.message
                      ? serviceMessage(app.message)
                      : stateLabel[app.state]}</span
                  >
                </span>
              </li>
            {/each}
          </ul>
          {#if ws.failedApps.length}
            <div class="control">
              <Button
                icon="arrows-clockwise"
                disabled={ws.auth.busy || ws.connecting}
                onclick={() => {
                  ws.accountOpen = false;
                  ws.reconnect();
                }}>{reconnectLabel}</Button
              >
            </div>
          {/if}
        </section>
      {/if}

      <section>
        <h3 class="band">{t("Appearance")}</h3>
        <div class="control">
          <Segmented
            value={theme.preference}
            options={themeSegments}
            label={t("Appearance")}
            onchange={(value) => theme.set(value)}
          />
        </div>
      </section>

      <section>
        <h3 class="band">{t("Language")}</h3>
        <div class="control">
          <Segmented
            value={locale.language}
            options={languageSegments}
            label={t("Language")}
            onchange={(value) => locale.set(value)}
          />
        </div>
      </section>

      {#if ws.auth.native && !ws.demo}
        <section>
          <h3 class="band">{t("Notifications")}</h3>
          {#each notifyOptions as option (option.name)}
            {@const checked = notifications.prefs[option.name]}
            <button
              type="button"
              role="switch"
              class="row"
              aria-checked={checked}
              disabled={option.name !== "enabled" &&
                !notifications.prefs.enabled}
              onclick={() => void notifications.set(option.name, !checked)}
            >
              <span class="row-lead"><Icon name={option.icon} size={24} /></span
              >
              <span class="row-main">{option.label}</span>
              <span class="switch" class:on={checked} aria-hidden="true"></span>
            </button>
          {/each}
          {#if !android}
            <button
              type="button"
              role="switch"
              class="row"
              aria-checked={tray.enabled}
              onclick={() => tray.set(!tray.enabled)}
            >
              <span class="row-lead"><Icon name="desktop" size={24} /></span>
              <span class="row-main">{t("Keep running in tray")}</span>
              <span class="switch" class:on={tray.enabled} aria-hidden="true"
              ></span>
            </button>
            {#if tray.startup !== null}
              <button
                type="button"
                role="switch"
                class="row"
                aria-checked={tray.startup}
                onclick={() => void tray.setStartup(!tray.startup)}
              >
                <span class="row-lead"><Icon name="power" size={24} /></span>
                <span class="row-main">{t("Start with the computer")}</span>
                <span class="switch" class:on={tray.startup} aria-hidden="true"
                ></span>
              </button>
            {/if}
          {/if}
        </section>
      {/if}

      {#if android && ws.auth.native && !ws.demo}
        <button
          type="button"
          class="row"
          onclick={() => (ws.phoneCalendarOpen = true)}
        >
          <span class="row-lead"><Icon name="calendar-check" size={24} /></span>
          <span class="row-main">
            <span>{t("Phone calendar")}</span>
            {#if phoneCalendar.prefs.calendar}<span class="row-sub"
                >{phoneCalendar.prefs.calendar.name}</span
              >{/if}
          </span>
          <Icon name="caret-right" size={20} class="chev" />
        </button>
      {/if}

      <button
        type="button"
        class="row"
        onclick={() => {
          ws.accountOpen = false;
          updates.show();
        }}
      >
        <span class="row-lead"><Icon name="info" size={24} /></span>
        <span class="row-main">{t("About MIA++")}</span>
        {#if updates.phase.kind === "ready"}
          <span class="update-pill">{t("Update ready")}</span>
        {/if}
        <Icon name="caret-right" size={20} class="chev" />
      </button>
    </div>

    {#snippet footer()}
      {#if ws.demo}
        <!-- The sign-in page takes the sheet away with the workspace. Closed
             first, Android would step back in the history and undo this. -->
        <Button icon="door-open" onclick={() => void goto("/login")}
          >{t("Leave sample workspace")}</Button
        >
      {:else}
        <Button
          variant="danger"
          icon="sign-out"
          disabled={ws.auth.busy}
          onclick={() => {
            ws.accountOpen = false;
            ws.logoutOpen = true;
          }}>{t("Log out")}</Button
        >
      {/if}
    {/snippet}
  </Sheet>
{:else}
  <DropdownMenu.Root>
    <DropdownMenu.Trigger
      class={["account", collapsed && "icon-only tap"]}
      aria-label={t("Account and settings for {name}", { name })}
    >
      <span class="avatar" aria-hidden="true">{initials}</span>
      {#if !collapsed}
        <span class="who">
          <span class="name">{name}</span>
          <span class="sub"
            >{ws.demo
              ? t("Browser preview")
              : ws.auth.status.username || "myITS"}</span
          >
        </span>
        <Icon name="caret-up-down" size={18} class="caret" />
      {/if}
      {#if ws.failedApps.length}<span class="alert" aria-hidden="true"
        ></span>{/if}
    </DropdownMenu.Trigger>
    <DropdownMenu.Portal>
      <DropdownMenu.Content
        class="ui-menu account-menu"
        side="top"
        align="start"
        sideOffset={6}
        collisionPadding={8}
      >
        <div class="menu-head">
          <span class="avatar lg" aria-hidden="true">{initials}</span>
          <span class="who">
            <span class="name">{name}</span>
            <span class="sub"
              >{ws.demo
                ? t("Sample workspace in your browser")
                : ws.auth.status.username || t("Signed in with myITS")}</span
            >
          </span>
        </div>

        {#if troubled}
          <DropdownMenu.Separator class="ui-menu-separator" />
          <DropdownMenu.Group>
            <DropdownMenu.GroupHeading class="ui-menu-label"
              >{t("Connections")}</DropdownMenu.GroupHeading
            >
            {#each ws.auth.status.apps as app (app.app)}
              <div class="service">
                <span class={["state-dot", app.state]} aria-hidden="true"
                ></span>
                <span>{appNames[app.app]}</span>
                <span class="state">{stateLabel[app.state]}</span>
                {#if app.message}
                  <span class="reason">{serviceMessage(app.message)}</span>
                {/if}
              </div>
            {/each}
            {#if ws.failedApps.length}
              <DropdownMenu.Item
                class="ui-menu-item"
                disabled={ws.auth.busy || ws.connecting}
                onSelect={() => ws.reconnect()}
              >
                <Icon name="arrows-clockwise" size={20} />{reconnectLabel}
              </DropdownMenu.Item>
            {/if}
          </DropdownMenu.Group>
        {/if}

        <DropdownMenu.Separator class="ui-menu-separator" />
        <DropdownMenu.RadioGroup
          value={theme.preference}
          onValueChange={(value) => theme.set(value as typeof theme.preference)}
        >
          <DropdownMenu.GroupHeading class="ui-menu-label"
            >{t("Appearance")}</DropdownMenu.GroupHeading
          >
          {#each themeOptions as option (option.value)}
            <DropdownMenu.RadioItem class="ui-menu-item" value={option.value}>
              {#snippet children({ checked })}
                <Icon name={option.icon} size={20} />
                {t(option.label)}
                {#if checked}<Icon
                    name="check"
                    size={18}
                    weight="bold"
                    class="trail"
                  />{/if}
              {/snippet}
            </DropdownMenu.RadioItem>
          {/each}
        </DropdownMenu.RadioGroup>

        <DropdownMenu.Separator class="ui-menu-separator" />
        <LanguageOptions />

        {#if ws.auth.native && !ws.demo}
          <DropdownMenu.Separator class="ui-menu-separator" />
          <DropdownMenu.Group>
            <DropdownMenu.GroupHeading class="ui-menu-label"
              >{t("Notifications")}</DropdownMenu.GroupHeading
            >
            {#each notifyOptions as option (option.name)}
              <DropdownMenu.CheckboxItem
                class="ui-menu-item"
                closeOnSelect={false}
                disabled={option.name !== "enabled" &&
                  !notifications.prefs.enabled}
                checked={notifications.prefs[option.name]}
                onCheckedChange={(value) =>
                  void notifications.set(option.name, value)}
              >
                {#snippet children({ checked })}
                  <Icon name={option.icon} size={20} />
                  {option.label}
                  {#if checked}<Icon
                      name="check"
                      size={18}
                      weight="bold"
                      class="trail"
                    />{/if}
                {/snippet}
              </DropdownMenu.CheckboxItem>
            {/each}
            {#if !android}
              <DropdownMenu.CheckboxItem
                class="ui-menu-item"
                closeOnSelect={false}
                checked={tray.enabled}
                onCheckedChange={(value) => tray.set(value)}
              >
                {#snippet children({ checked })}
                  <Icon name="desktop" size={20} />
                  {t("Keep running in tray")}
                  {#if checked}<Icon
                      name="check"
                      size={18}
                      weight="bold"
                      class="trail"
                    />{/if}
                {/snippet}
              </DropdownMenu.CheckboxItem>
              {#if tray.startup !== null}
                <DropdownMenu.CheckboxItem
                  class="ui-menu-item"
                  closeOnSelect={false}
                  checked={tray.startup}
                  onCheckedChange={(value) => void tray.setStartup(value)}
                >
                  {#snippet children({ checked })}
                    <Icon name="power" size={20} />
                    {t("Start with the computer")}
                    {#if checked}<Icon
                        name="check"
                        size={18}
                        weight="bold"
                        class="trail"
                      />{/if}
                  {/snippet}
                </DropdownMenu.CheckboxItem>
              {/if}
            {/if}
          </DropdownMenu.Group>
        {/if}

        <div class="menu-end">
          {#if android && ws.auth.native && !ws.demo}
            <DropdownMenu.Item
              class="ui-menu-item"
              onSelect={() => (ws.phoneCalendarOpen = true)}
            >
              <Icon name="calendar-check" size={20} />{t("Phone calendar")}
            </DropdownMenu.Item>
          {/if}
          <UpdateMenuItem />
          <DropdownMenu.Item
            class="ui-menu-item keyboard-only"
            onSelect={() => (ws.shortcutsOpen = true)}
          >
            <Icon name="keyboard" size={20} />{t("Keyboard shortcuts")}
            <span class="trail"><Kbd keys={["?"]} /></span>
          </DropdownMenu.Item>
          {#if ws.demo}
            <DropdownMenu.Item
              class="ui-menu-item"
              onSelect={() => void goto("/login")}
            >
              <Icon name="door-open" size={20} />{t("Leave sample workspace")}
            </DropdownMenu.Item>
          {:else}
            <DropdownMenu.Item
              class="ui-menu-item danger"
              disabled={ws.auth.busy}
              onSelect={() => (ws.logoutOpen = true)}
            >
              <Icon name="sign-out" size={20} />{t("Log out")}
            </DropdownMenu.Item>
          {/if}
        </div>
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  </DropdownMenu.Root>
{/if}

<style>
  :global(.account) {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-2-5);
    width: 100%;
    height: 3.25rem;
    padding: 0 var(--space-2-5) 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  :global(.account:hover),
  :global(.account[data-state="open"]) {
    background: var(--hover);
  }
  :global(.account.icon-only) {
    justify-content: center;
    width: var(--control-row);
    height: var(--control-row);
    padding: 0;
    margin-inline: auto;
  }
  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    width: 2rem;
    height: 2rem;
    border-radius: 50%;
    background: var(--primary);
    color: var(--primary-on);
    font: 600 var(--text-3xs) / 1 var(--font-sans);
    letter-spacing: 0.02em;
  }
  .avatar.lg {
    width: 2.5rem;
    height: 2.5rem;
    font-size: var(--text-sm);
  }
  .who {
    display: grid;
    flex: 1;
    min-width: 0;
    gap: 0.125rem;
  }
  .name,
  .sub {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    font-size: var(--text-sm);
    font-weight: 500;
    line-height: 1.2;
  }
  .sub {
    color: var(--fg-muted);
    font-size: var(--text-2xs);
    line-height: 1.2;
  }
  :global(.account .caret) {
    color: var(--fg-muted);
  }
  .alert {
    position: absolute;
    top: 0.5rem;
    left: 2rem;
    width: 0.625rem;
    height: 0.625rem;
    border-radius: 50%;
    background: var(--warning);
    box-shadow: 0 0 0 2px var(--bg-sidebar);
  }
  /* On the rim of the circle, clear of the initials. */
  :global(.account.icon-only) .alert {
    top: 0.125rem;
    left: auto;
    right: 0.125rem;
  }
  /* In a window too low for the whole menu its settings scroll, and the way
     out stays in sight under them. */
  :global(.account-menu) {
    width: 19rem;
    scroll-padding-bottom: 9rem;
  }
  /* At the height the app opens with, slimmer rows let the whole menu fit. */
  @media (max-height: 56rem) and (pointer: fine) {
    :global(.account-menu .ui-menu-item) {
      min-height: var(--control-md);
    }
  }
  .menu-end {
    position: sticky;
    bottom: calc(var(--space-1-5) * -1);
    margin-bottom: calc(var(--space-1-5) * -1);
    padding-bottom: var(--space-1-5);
    background: var(--surface);
  }
  .menu-head {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2-5);
  }
  /* The menu has the room to spell out what the sidebar cuts short. */
  .menu-head :is(.name, .sub) {
    white-space: normal;
    overflow-wrap: anywhere;
  }
  .service {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: var(--space-3);
    padding: var(--space-1-5) var(--space-2-5);
    font-size: var(--text-sm);
  }
  .state,
  .reason {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .state {
    margin-inline-start: auto;
  }
  /* Under the service's name. */
  .reason {
    flex-basis: 100%;
    padding-inline-start: calc(1.25rem + var(--space-3));
  }
  /* Centred where the other rows have their icons, here and in the sheet. */
  .state-dot {
    flex: none;
    width: 0.4375rem;
    height: 0.4375rem;
    margin-inline: calc((1.25rem - 0.4375rem) / 2);
    border-radius: 50%;
    background: var(--fg-faint);
  }
  .state-dot.connected {
    background: var(--success);
  }
  .state-dot.failed {
    background: var(--warning);
  }
  .state-dot.checking {
    animation: pulse 1.2s var(--ease-in-out) infinite alternate;
  }
  @keyframes pulse {
    to {
      opacity: 0.35;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .state-dot.checking {
      animation: none;
    }
  }
  @media (forced-colors: active) {
    .state-dot,
    .alert {
      border: 1px solid CanvasText;
    }
    /* The initials keep the button colours the circle is drawn in. */
    .avatar {
      forced-color-adjust: none;
    }
  }
  /* The avatar and the account stand on the lines of the rows below. */
  .owner {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
    line-height: 1.35;
    overflow-wrap: anywhere;
  }
  /* The sheet is the frame, so its groups run to its edges. */
  .groups {
    margin: var(--space-2) calc(var(--inset) * -1) calc(var(--inset) * -1);
  }
  .groups :is(.band, .row, .control) {
    border-top: 1px solid var(--line);
  }
  .groups ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  /* One line each, with its switch or arrow level with it. */
  .groups button.row {
    --row-text: 1.75rem;
    align-items: center;
  }
  .groups .row:disabled {
    opacity: 0.5;
  }
  .groups .state-dot {
    width: 0.625rem;
    height: 0.625rem;
    margin-inline-start: calc((1.5rem - 0.625rem) / 2);
  }
  .control {
    display: grid;
    padding: var(--space-4) var(--inset);
  }
  .control > :global(.btn) {
    justify-self: start;
  }
  .control :global(.segmented button) {
    flex: 1;
  }
  .switch {
    position: relative;
    flex: none;
    width: 2.75rem;
    height: 1.625rem;
    border-radius: var(--radius-pill);
    background: var(--line-strong);
    transition: background-color var(--dur-2) var(--ease-out);
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 0.1875rem;
    left: 0.1875rem;
    width: 1.25rem;
    height: 1.25rem;
    border-radius: 50%;
    background: var(--surface);
    transition: translate var(--dur-2) var(--ease-out);
  }
  .switch.on {
    background: var(--primary);
  }
  .switch.on::after {
    translate: 1.125rem 0;
    background: var(--primary-on);
  }
</style>
