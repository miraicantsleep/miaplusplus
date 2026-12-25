<script lang="ts">
  import { DropdownMenu } from "bits-ui";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { languages, locale, t } from "$lib/i18n/locale.svelte";
</script>

<DropdownMenu.RadioGroup
  value={locale.language}
  onValueChange={(value) => locale.set(value)}
>
  <DropdownMenu.GroupHeading class="ui-menu-label"
    >{t("Language")}</DropdownMenu.GroupHeading
  >
  {#each languages as option (option.value)}
    <DropdownMenu.RadioItem
      class="ui-menu-item"
      value={option.value}
      closeOnSelect={false}
    >
      {#snippet children({ checked })}
        <span lang={option.value}>{option.name}</span>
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
