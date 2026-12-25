<script lang="ts">
  import Icon from "./Icon.svelte";
  let { size = 16 }: { size?: number } = $props();
</script>

<span class="spinner">
  <Icon name="circle-notch" weight="bold" {size} class="spin" />
</span>

<style>
  .spinner {
    display: inline-flex;
    color: currentColor;
  }
</style>
