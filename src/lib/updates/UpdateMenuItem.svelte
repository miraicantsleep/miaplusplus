<script lang="ts">
  import { DropdownMenu } from "bits-ui";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { updates } from "./updates.svelte";
</script>

<DropdownMenu.Separator class="ui-menu-separator" />
<DropdownMenu.Item class="ui-menu-item" onSelect={() => updates.show()}>
  <Icon name="info" size={20} />
  {t("About MIA++")}
  {#if updates.phase.kind === "ready"}
    <span class="trail update-pill">{t("Update ready")}</span>
  {/if}
</DropdownMenu.Item>
