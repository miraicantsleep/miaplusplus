<script lang="ts" module>
  import icons from "virtual:phosphor-icons";
  export type IconName = keyof typeof icons;
  export type IconWeight = "regular" | "fill" | "duotone" | "bold";
</script>

<script lang="ts">
  import type { SVGAttributes } from "svelte/elements";

  let {
    name,
    size = 20,
    weight = "regular",
    class: className,
    ...attributes
  }: Omit<SVGAttributes<SVGSVGElement>, "name"> & {
    name: IconName;
    /** 18 beside small text, 20 in controls, 24 in navigation, menus and
     *  sheets, 26 in front of a name; larger for empty states. */
    size?: number;
    weight?: IconWeight;
  } = $props();

  const geometry = $derived.by(() => {
    const set = icons[name] as Partial<Record<IconWeight, string>>;
    return set[weight] ?? set.regular ?? Object.values(set)[0];
  });
</script>

<svg
  {...attributes}
  class={["icon", className]}
  width={size}
  height={size}
  viewBox="0 0 256 256"
  fill="currentColor"
  aria-hidden="true"
  focusable="false"
>
  {@html geometry}
</svg>

<style>
  .icon {
    flex: none;
    display: inline-block;
    vertical-align: middle;
  }
</style>
