<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { DropdownMenu } from "bits-ui";
  import { goto } from "$app/navigation";
  import { appNames } from "$lib/auth.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import LanguageOptions from "$lib/components/LanguageOptions.svelte";
  import UpdateMenuItem from "$lib/updates/UpdateMenuItem.svelte";
  import { theme, themeOptions } from "$lib/styles/theme.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { notifications } from "../notify/notifications.svelte";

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
</script>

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
              <span class={["state-dot", app.state]} aria-hidden="true"></span>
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
      <UpdateMenuItem />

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
        </DropdownMenu.Group>
      {/if}

      <DropdownMenu.Separator class="ui-menu-separator" />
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
  @media (forced-colors: active) {
    .state-dot,
    .alert {
      border: 1px solid CanvasText;
    }
  }
</style>
