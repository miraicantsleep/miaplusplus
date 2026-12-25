<script lang="ts" module>
  export type SwitcherCourse = {
    /** The page it opens. */
    href: string;
    title: string;
    /** The course's full name, for its line tag. */
    name?: string;
    /** Shown instead of a tag, as Latest does with a clock. */
    icon?: IconName;
  };
</script>

<script lang="ts">
  import { DropdownMenu } from "bits-ui";
  import { goto } from "$app/navigation";
  import { t } from "$lib/i18n/locale.svelte";
  import Icon, { type IconName } from "../ui/Icon.svelte";
  import CourseTag from "./CourseTag.svelte";

  /**
   * The name of the course a page is about, which opens the list of the
   * others: another course is two presses away, without going back first.
   */
  let { current, courses }: { current: string; courses: SwitcherCourse[] } =
    $props();
  const shown = $derived(courses.find((course) => course.href === current));
</script>

{#snippet mark(course: SwitcherCourse, size: "sm" | "md")}
  {#if course.name}<CourseTag name={course.name} {size} />{:else if course.icon}
    <span class={["glyph", size]}
      ><Icon name={course.icon} size={size === "md" ? 28 : 20} /></span
    >
  {/if}
{/snippet}

<DropdownMenu.Root>
  <DropdownMenu.Trigger class="course-switcher">
    {#if shown}{@render mark(shown, "md")}{/if}
    <!-- The arrow follows the last word, wherever a long name breaks. -->
    <span class="title"
      >{shown?.title ?? ""}&nbsp;<span class="caret" aria-hidden="true"
        ><Icon name="caret-down" size={18} weight="bold" /></span
      ></span
    >
    <span class="sr-only">{t("Switch course")}</span>
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      class="ui-menu course-menu"
      align="start"
      sideOffset={8}
      aria-label={t("Switch course")}
    >
      <DropdownMenu.RadioGroup value={current}>
        {#each courses as course (course.href)}
          <DropdownMenu.RadioItem
            class="ui-menu-item"
            value={course.href}
            onSelect={() => void goto(course.href, { replaceState: true })}
          >
            {#snippet children({ checked })}
              {@render mark(course, "sm")}
              <span class="option">{course.title}</span>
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
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>

<style>
  /* The heading's own type, with room around it to press. */
  :global(.course-switcher) {
    display: inline-flex;
    align-items: flex-start;
    gap: var(--space-3);
    max-width: calc(100% + var(--space-4));
    margin: calc(var(--space-1-5) * -1) calc(var(--space-2) * -1);
    padding: var(--space-1-5) var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--fg);
    font: inherit;
    letter-spacing: inherit;
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  :global(.course-switcher:hover),
  :global(.course-switcher[data-state="open"]) {
    background: var(--hover);
  }
  /* The tag stays with the first line of a name that wraps. */
  :global(.course-switcher > .tag),
  .glyph.md {
    margin-top: var(--space-1);
  }
  .title {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .caret {
    display: inline-grid;
    place-items: center;
    width: var(--control-sm);
    height: var(--control-sm);
    margin-inline-start: var(--space-1);
    vertical-align: 0.125em;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--fg);
  }
  .glyph {
    display: grid;
    flex: none;
    place-items: center;
    height: 1.75rem;
    color: var(--fg-muted);
  }
  /* In the list it is as wide as the tags, so every name starts in line. */
  .glyph.sm {
    width: 2.625rem;
    height: 1.375rem;
  }
  :global(.course-menu) {
    width: min(24rem, calc(100vw - 2rem));
  }
  :global(.course-menu .ui-menu-item) {
    min-height: 3rem;
  }
  .option {
    flex: 1;
    min-width: 0;
    line-height: 1.35;
  }
</style>
