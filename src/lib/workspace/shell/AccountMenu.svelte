<script lang="ts">
  import { languages, locale, t } from "$lib/i18n/locale.svelte";
  import { DropdownMenu } from "bits-ui";
  import { goto } from "$app/navigation";
  import { appNames } from "$lib/auth.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import Sheet from "$lib/components/ui/Sheet.svelte";
  import LanguageOptions from "$lib/components/LanguageOptions.svelte";
  import { updates } from "$lib/updates/updates.svelte";
  import { theme, themeOptions } from "$lib/styles/theme.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { notifications } from "../notify/notifications.svelte";
  import { background } from "../background.svelte";
  import { android } from "$lib/platform";

  const notifyOptions = $derived([
    { name: "enabled", label: t("Show notifications"), icon: "bell" },
    {
      name: "classes",
      label: t("Classes starting soon"),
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
            label: t("Check in background"),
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
  const stateLabel = $derived({
    connected: t("Connected"),
    checking: t("Connecting"),
    failed: t("Needs attention"),
  } as const);
  let sheetOpen = $state(false);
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
    class="account icon-only"
    aria-label={t("Account and settings for {name}", { name })}
    aria-expanded={sheetOpen}
    onclick={() => (sheetOpen = true)}
  >
    <span class="avatar" aria-hidden="true">{initials}</span>
    {#if ws.failedApps.length}<span class="alert" aria-hidden="true"
      ></span>{/if}
  </button>

  <Sheet bind:open={sheetOpen} title={name}>
    {#snippet header()}
      <span class="avatar" aria-hidden="true">{initials}</span>
      <span class="sheet-sub"
        >{ws.demo
          ? t("Sample workspace in your browser")
          : ws.auth.status.username || t("Signed in with myITS")}</span
      >
    {/snippet}

    <div class="sheet-sections">
      {#if !ws.demo && ws.auth.status.apps.some((app) => app.state !== "connected")}
        <section class="sheet-group">
          <h3 class="sheet-label">{t("Connections")}</h3>
          <div class="sheet-card">
            {#each ws.auth.status.apps as app (app.app)}
              <div class="service sheet-row" title={app.message ?? undefined}>
                <span class={["state-dot", app.state]} aria-hidden="true"
                ></span>
                <span>{appNames[app.app]}</span>
                <span class="state">{stateLabel[app.state]}</span>
              </div>
            {/each}
          </div>
          {#if ws.failedApps.length}
            <Button
              variant="secondary"
              icon="arrows-clockwise"
              disabled={ws.auth.busy || ws.connecting}
              onclick={() => {
                sheetOpen = false;
                ws.reconnect();
              }}>{t("Reconnect services")}</Button
            >
          {/if}
        </section>
      {/if}

      <section class="sheet-group">
        <h3 class="sheet-label">{t("Appearance")}</h3>
        <div class="full-seg">
          <Segmented
            value={theme.preference}
            options={themeSegments}
            label={t("Appearance")}
            onchange={(value) => theme.set(value)}
          />
        </div>
      </section>

      <section class="sheet-group">
        <h3 class="sheet-label">{t("Language")}</h3>
        <div class="full-seg">
          <Segmented
            value={locale.language}
            options={languageSegments}
            label={t("Language")}
            onchange={(value) => locale.set(value)}
          />
        </div>
      </section>

      {#if ws.auth.native && !ws.demo}
        <section class="sheet-group">
          <h3 class="sheet-label">{t("Notifications")}</h3>
          <div class="sheet-card">
            {#each notifyOptions as option (option.name)}
              {@const checked = notifications.prefs[option.name]}
              {@const disabled =
                option.name !== "enabled" && !notifications.prefs.enabled}
              <button
                type="button"
                role="switch"
                class="toggle-row"
                aria-checked={checked}
                {disabled}
                onclick={() => void notifications.set(option.name, !checked)}
              >
                <Icon name={option.icon} size={16} />
                <span class="toggle-label">{option.label}</span>
                <span class="switch" class:on={checked} aria-hidden="true"
                ></span>
              </button>
            {/each}
            {#if !android}
              <button
                type="button"
                role="switch"
                class="toggle-row"
                aria-checked={background.runInBackground}
                onclick={() =>
                  void background.setRunInBackground(
                    !background.runInBackground,
                  )}
              >
                <Icon name="desktop" size={16} />
                <span class="toggle-label">{t("Run in background")}</span>
                <span
                  class="switch"
                  class:on={background.runInBackground}
                  aria-hidden="true"
                ></span>
              </button>
              <button
                type="button"
                role="switch"
                class="toggle-row"
                aria-checked={background.autostart}
                disabled={background.autostartBusy}
                onclick={() =>
                  void background.setAutostart(!background.autostart)}
              >
                <Icon name="arrows-clockwise" size={16} />
                <span class="toggle-label">{t("Start automatically")}</span>
                <span
                  class="switch"
                  class:on={background.autostart}
                  aria-hidden="true"
                ></span>
              </button>
            {/if}
          </div>
        </section>
      {/if}

      <section class="sheet-group">
        <button
          type="button"
          class="sheet-action"
          onclick={() => {
            sheetOpen = false;
            updates.show();
          }}
        >
          <Icon name="info" size={16} />
          <span class="toggle-label">{t("About MIA++")}</span>
          {#if updates.phase.kind === "ready"}
            <span class="update-pill">{t("Update ready")}</span>
          {:else}
            <Icon name="caret-right" size={14} />
          {/if}
        </button>
      </section>
    </div>

    {#snippet footer()}
      {#if ws.demo}
        <Button
          variant="secondary"
          icon="door-open"
          class="sheet-foot-btn"
          onclick={() => {
            sheetOpen = false;
            void goto("/login");
          }}>{t("Leave sample workspace")}</Button
        >
      {:else}
        <Button
          variant="danger"
          icon="sign-out"
          class="sheet-foot-btn"
          disabled={ws.auth.busy}
          onclick={() => {
            sheetOpen = false;
            ws.logoutOpen = true;
          }}>{t("Log out")}</Button
        >
      {/if}
    {/snippet}
  </Sheet>
{:else}
  <DropdownMenu.Root>
    <DropdownMenu.Trigger
      class={["account", (collapsed || compact) && "icon-only"]}
      aria-label={t("Account and settings for {name}", { name })}
    >
      <span class="avatar" aria-hidden="true">{initials}</span>
      {#if !collapsed && !compact}
        <span class="who">
          <span class="name">{name}</span>
          <span class="sub"
            >{ws.demo
              ? t("Browser preview")
              : ws.auth.status.username || "myITS"}</span
          >
        </span>
        <Icon name="caret-up-down" size={14} class="caret" />
      {/if}
      {#if ws.failedApps.length}<span class="alert" aria-hidden="true"
        ></span>{/if}
    </DropdownMenu.Trigger>
    <DropdownMenu.Portal>
      <DropdownMenu.Content
        class="ui-menu account-menu"
        side={compact ? "bottom" : "top"}
        align={compact ? "end" : "start"}
        sideOffset={6}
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

        <!-- Connections show only when one is not connected: all-well is the
           normal state and needs no list of green dots. -->
        {#if !ws.demo && ws.auth.status.apps.some((app) => app.state !== "connected")}
          <DropdownMenu.Separator class="ui-menu-separator" />
          <DropdownMenu.Group>
            <DropdownMenu.GroupHeading class="ui-menu-label"
              >{t("Connections")}</DropdownMenu.GroupHeading
            >
            {#each ws.auth.status.apps as app (app.app)}
              <div class="service" title={app.message ?? undefined}>
                <span class={["state-dot", app.state]} aria-hidden="true"
                ></span>
                <span>{appNames[app.app]}</span>
                <span class="state">{stateLabel[app.state]}</span>
              </div>
            {/each}
            {#if ws.failedApps.length}
              <DropdownMenu.Item
                class="ui-menu-item"
                disabled={ws.auth.busy || ws.connecting}
                onSelect={() => ws.reconnect()}
              >
                <Icon name="arrows-clockwise" size={16} />{t(
                  "Reconnect services",
                )}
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
                <Icon name={option.icon} size={16} />
                {t(option.label)}
                {#if checked}<Icon
                    name="check"
                    size={14}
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
                  <Icon name={option.icon} size={16} />
                  {option.label}
                  {#if checked}<Icon
                      name="check"
                      size={14}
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
                checked={background.runInBackground}
                onCheckedChange={(value) =>
                  void background.setRunInBackground(value)}
              >
                {#snippet children({ checked })}
                  <Icon name="desktop" size={16} />
                  {t("Run in background")}
                  {#if checked}<Icon
                      name="check"
                      size={14}
                      weight="bold"
                      class="trail"
                    />{/if}
                {/snippet}
              </DropdownMenu.CheckboxItem>
              <DropdownMenu.CheckboxItem
                class="ui-menu-item"
                closeOnSelect={false}
                disabled={background.autostartBusy}
                checked={background.autostart}
                onCheckedChange={(value) => void background.setAutostart(value)}
              >
                {#snippet children({ checked })}
                  <Icon name="arrows-clockwise" size={16} />
                  {t("Start automatically")}
                  {#if checked}<Icon
                      name="check"
                      size={14}
                      weight="bold"
                      class="trail"
                    />{/if}
                {/snippet}
              </DropdownMenu.CheckboxItem>
            {/if}
          </DropdownMenu.Group>
        {/if}

        <DropdownMenu.Separator class="ui-menu-separator" />
        <DropdownMenu.Item class="ui-menu-item" onSelect={() => updates.show()}>
          <Icon name="info" size={16} />{t("About MIA++")}
          {#if updates.phase.kind === "ready"}
            <span class="trail update-pill">{t("Update ready")}</span>
          {/if}
        </DropdownMenu.Item>
        <DropdownMenu.Item
          class="ui-menu-item keyboard-only"
          onSelect={() => (ws.shortcutsOpen = true)}
        >
          <Icon name="keyboard" size={16} />{t("Keyboard shortcuts")}
          <span class="trail"><Kbd keys={["?"]} /></span>
        </DropdownMenu.Item>
        {#if ws.demo}
          <DropdownMenu.Item
            class="ui-menu-item"
            onSelect={() => void goto("/login")}
          >
            <Icon name="door-open" size={16} />{t("Leave sample workspace")}
          </DropdownMenu.Item>
        {:else}
          <DropdownMenu.Item
            class="ui-menu-item danger"
            disabled={ws.auth.busy}
            onSelect={() => (ws.logoutOpen = true)}
          >
            <Icon name="sign-out" size={16} />{t("Log out")}
          </DropdownMenu.Item>
        {/if}
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  </DropdownMenu.Root>
{/if}

<style>
  :global(.account) {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    height: 2.5rem;
    padding: 0 var(--space-2) 0 var(--space-1-5);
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
    width: 2.25rem;
    height: 2.25rem;
    padding: 0;
    margin-inline: auto;
  }
  @media (pointer: coarse) {
    :global(.account.icon-only) {
      width: var(--target-touch);
      height: var(--target-touch);
    }
  }
  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    width: 1.5rem;
    height: 1.5rem;
    border-radius: 50%;
    background: var(--primary);
    color: var(--primary-on);
    font: 600 var(--text-3xs) / 1 var(--font-sans);
    letter-spacing: 0.02em;
  }
  .avatar.lg {
    width: 2rem;
    height: 2rem;
    font-size: var(--text-xs);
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
    top: 0.25rem;
    left: 1.5rem;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--warning);
    box-shadow: 0 0 0 2px var(--bg-sidebar);
  }
  :global(.account.icon-only) .alert {
    left: auto;
    right: 0.25rem;
  }
  :global(.account-menu) {
    width: 16rem;
  }
  .menu-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2);
  }
  .service {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: 1.75rem;
    padding: 0 var(--space-2);
    font-size: var(--text-sm);
  }
  .state {
    margin-inline-start: auto;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .state-dot {
    width: 0.4375rem;
    height: 0.4375rem;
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
  }
  .sheet-sub {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sheet-sections {
    display: grid;
    gap: var(--space-5);
  }
  .sheet-group {
    display: grid;
    gap: var(--space-2);
  }
  .sheet-label {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .full-seg :global(.segmented) {
    display: flex;
    width: 100%;
  }
  .full-seg :global(.segmented button) {
    flex: 1;
    min-height: 2.25rem;
  }
  .sheet-card {
    display: grid;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    overflow: hidden;
  }
  .sheet-row {
    min-height: 2.5rem;
    padding: 0 var(--space-3);
  }
  .sheet-row + .sheet-row {
    border-top: 1px solid var(--line);
  }
  .toggle-row,
  .sheet-action {
    display: flex;
    align-items: center;
    gap: var(--space-2-5, 0.625rem);
    width: 100%;
    min-height: 2.75rem;
    padding: 0 var(--space-3);
    border: 0;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: var(--text-sm);
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .toggle-row + .toggle-row {
    border-top: 1px solid var(--line);
  }
  .toggle-row:hover:not(:disabled),
  .sheet-action:hover {
    background: var(--hover);
  }
  .toggle-row:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .toggle-row :global(.icon),
  .sheet-action :global(.icon) {
    color: var(--fg-muted);
    flex: none;
  }
  .toggle-label {
    flex: 1;
    min-width: 0;
  }
  .switch {
    position: relative;
    flex: none;
    width: 2.125rem;
    height: 1.25rem;
    border-radius: var(--radius-pill);
    background: var(--line-strong);
    transition: background-color var(--dur-2) var(--ease-out);
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 0.125rem;
    left: 0.125rem;
    width: 1rem;
    height: 1rem;
    border-radius: 50%;
    background: var(--surface);
    transition: translate var(--dur-2) var(--ease-out);
  }
  .switch.on {
    background: var(--primary);
  }
  .switch.on::after {
    translate: 0.875rem 0;
    background: var(--primary-on);
  }
  .sheet-action {
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--surface-2);
  }
  .update-pill {
    font-size: var(--text-xs);
    font-weight: 500;
    color: var(--accent-ink);
  }
  :global(.sheet-foot-btn) {
    flex: 1;
    justify-content: center;
  }
</style>
