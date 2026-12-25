<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { DropdownMenu } from "bits-ui";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import { theme, themeOptions } from "$lib/styles/theme.svelte";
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
    {#snippet child({ props })}
      <IconButton
        {...props}
        icon={current.icon}
        label={`${t("Appearance and language")} · ${t(current.label)}`}
      />
    {/snippet}
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      class="ui-menu"
      align="end"
      sideOffset={6}
      style="min-width: 14rem"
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
      <UpdateMenuItem />
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>
