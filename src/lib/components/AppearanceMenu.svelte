<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { DropdownMenu } from "bits-ui";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import { theme, themeOptions } from "$lib/styles/theme.svelte";
  import { mergeProps } from "bits-ui";
  import LanguageOptions from "$lib/components/LanguageOptions.svelte";
  import UpdateMenuItem from "$lib/updates/UpdateMenuItem.svelte";

  /** Light, dark or system, for screens outside the workspace. */
  const current = $derived(
    themeOptions.find((option) => option.value === theme.preference) ??
      themeOptions[0],
  );
</script>

<DropdownMenu.Root>
  <DropdownMenu.Trigger>
    {#snippet child({ props: menuProps })}
      <Tooltip label={t("Appearance and language")}>
        {#snippet trigger(tipProps)}
          <button
            {...mergeProps(menuProps, tipProps)}
            type="button"
            class="trigger"
            aria-label={`${t("Appearance and language")} · ${t(current.label)}`}
          >
            <Icon name={current.icon} size={16} />
          </button>
        {/snippet}
      </Tooltip>
    {/snippet}
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      class="ui-menu"
      align="end"
      sideOffset={6}
      style="min-width: 10rem"
    >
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
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>

<style>
  .trigger {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
  }
  .trigger:hover,
  .trigger[data-state="open"] {
    background: var(--hover);
    color: var(--fg);
  }
  /* A finger gets the full target, like the app's other icon buttons. */
  @media (pointer: coarse) {
    .trigger {
      width: var(--target-touch);
      height: var(--target-touch);
    }
  }
</style>
