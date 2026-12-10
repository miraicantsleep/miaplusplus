<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { Command, Dialog } from "bits-ui";
  import { goto } from "$app/navigation";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { abbreviate } from "$lib/components/course/courses.svelte";
  import Icon, { type IconName } from "$lib/components/ui/Icon.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import { theme } from "$lib/styles/theme.svelte";
  import { updates } from "$lib/updates/updates.svelte";
  import { android } from "$lib/platform";
  import { eventTimestamp, sampleAttendance, type AgendaEvent } from "../data";
  import { courseOf, dayLabel } from "$lib/workspace/display-format.svelte";
  import {
    filterMaterials,
    materialLook,
    sampleMaterials,
    type CourseMaterials,
    type Material,
  } from "../materials/materials";
  import { getWorkspace, sections } from "../workspace.svelte";

  /** Go anywhere, run any action, or find a class or deadline. */
  const ws = getWorkspace();
  let query = $state("");
  let pending: (() => void) | undefined;

  const words = $derived(
    query.toLocaleLowerCase().trim().split(/\s+/).filter(Boolean),
  );
  const matches = (text: string) => {
    const value = text.toLocaleLowerCase();
    return words.every((word) => value.includes(word));
  };

  type Action = {
    id: string;
    label: string;
    icon: IconName;
    keys?: string[];
    hidden?: boolean;
    run: () => void;
  };
  const actions = $derived<Action[]>([
    {
      id: "refresh",
      label: t("Refresh data"),
      icon: "arrows-clockwise",
      hidden: !ws.canRefresh,
      run: () => ws.refresh(),
    },
    {
      id: "reconnect",
      label: t("Reconnect services"),
      icon: "plugs-connected",
      hidden: !ws.failedApps.length,
      run: () => ws.reconnect(),
    },
    {
      id: "sidebar",
      label: ws.sidebarCollapsed ? t("Expand sidebar") : t("Collapse sidebar"),
      icon: "sidebar-simple",
      keys: ["["],
      run: () => ws.toggleSidebar(),
    },
    {
      id: "theme-light",
      label: t("Use light appearance"),
      icon: "sun",
      hidden: theme.preference === "light",
      run: () => theme.set("light"),
    },
    {
      id: "theme-dark",
      label: t("Use dark appearance"),
      icon: "moon",
      hidden: theme.preference === "dark",
      run: () => theme.set("dark"),
    },
    {
      id: "theme-system",
      label: t("Match system appearance"),
      icon: "desktop",
      hidden: theme.preference === "system",
      run: () => theme.set("system"),
    },
    {
      id: "about",
      label: t("About MIA++"),
      icon: "info",
      run: () => updates.show(),
    },
    {
      id: "updates",
      label:
        updates.phase.kind === "ready"
          ? android
            ? t("Update now")
            : t("Restart to update")
          : t("Check for updates"),
      icon: "download-simple",
      hidden: updates.phase.kind === "unsupported",
      run: () => {
        if (updates.phase.kind === "ready") {
          void updates.restart();
          return;
        }
        updates.show(true);
      },
    },
    {
      id: "shortcuts",
      label: t("Show keyboard shortcuts"),
      icon: "keyboard",
      keys: ["?"],
      run: () => (ws.shortcutsOpen = true),
    },
    ws.demo
      ? {
          id: "leave",
          label: t("Leave sample workspace"),
          icon: "door-open",
          run: () => void goto("/login"),
        }
      : {
          id: "logout",
          label: t("Log out"),
          icon: "sign-out",
          run: () => (ws.logoutOpen = true),
        },
  ]);

  const visiblePages = $derived(
    sections.filter((section) =>
      matches(`${t(section.label)} ${t(section.description)} ${section.label}`),
    ),
  );
  const visibleActions = $derived(
    actions.filter((action) => !action.hidden && matches(action.label)),
  );
  /** With no query, the next few items; with one, every match. */
  const items = $derived.by(() => {
    if (!words.length)
      return ws.events
        .filter((event) => eventTimestamp(event) >= ws.now)
        .slice(0, 5);
    return ws.events
      .filter((event) =>
        matches(
          [
            event.title,
            event.course,
            abbreviate(courseOf(event)),
            event.location,
            event.kind === "class" ? "class" : "deadline assignment due",
            dayLabel(event.date, ws.today),
            event.time,
          ].join(" "),
        ),
      )
      .slice(0, 30);
  });

  const matchedMaterials = $derived.by(() => {
    if (!words.length) return [];
    const source = ws.demo ? sampleMaterials() : ws.materials.data;
    if (!source) return [];
    const found = filterMaterials(source.courses, query, (course) =>
      ws.classroomName(course.name),
    );
    const list: {
      course: CourseMaterials;
      section: string;
      material: Material;
    }[] = [];
    for (const course of found) {
      for (const section of course.sections) {
        for (const material of section.materials) {
          list.push({ course, section: section.title, material });
          if (list.length >= 8) return list;
        }
      }
    }
    return list;
  });

  const matchedAttendance = $derived.by(() => {
    if (!words.length) return [];
    const list = ws.demo
      ? sampleAttendance
      : (ws.attendance.data?.courses ?? []);
    return list
      .filter((course) => {
        const display = ws.attendanceName(course);
        return matches(
          `${display.title} ${display.code ?? ""} ${course.nama_mk} ${abbreviate(course.nama_mk)} presensi attendance`,
        );
      })
      .slice(0, 5);
  });

  function run(action: () => void) {
    pending = action;
    ws.commandOpen = false;
  }

  function openItem(event: AgendaEvent) {
    run(() => ws.openEvent(event));
  }

  function openMaterial(course: CourseMaterials, material: Material) {
    if (material.kind === "page" && material.url) {
      run(
        () =>
          void goto(`/materials/read?course=${course.id}&id=${material.id}`),
      );
    } else if (material.url) {
      run(() => ws.openExternal(null, material.url));
    } else {
      run(() => void goto(`/materials?course=${course.id}`));
    }
  }

  $effect(() => {
    if (!ws.commandOpen) query = "";
  });
  // Materials and Presensi courses load on first use; a search is one.
  $effect(() => {
    if (ws.commandOpen && words.length) {
      ws.ensureMaterials();
      ws.ensureAttendance();
    }
  });
</script>

<Dialog.Root
  bind:open={ws.commandOpen}
  onOpenChangeComplete={(open) => {
    if (open) return;
    const next = pending;
    pending = undefined;
    next?.();
  }}
>
  <Dialog.Portal>
    <Dialog.Overlay class="ui-scrim" />
    <Dialog.Content class="ui-dialog top command" style="--dialog-width: 38rem">
      <Dialog.Title class="sr-only">{t("Command menu")}</Dialog.Title>
      <Dialog.Description class="sr-only"
        >{t(
          "Go to a page, run an action, or find a class or deadline.",
        )}</Dialog.Description
      >
      <Command.Root shouldFilter={false} loop label={t("Command menu")}>
        <div class="input">
          <Icon name="magnifying-glass" size={18} />
          <Command.Input
            bind:value={query}
            placeholder={t("Search classes, tasks, materials…")}
          />
          <span class="kbd-hint"><Kbd keys={["Esc"]} /></span>
          <button
            type="button"
            class="close-btn"
            aria-label={t("Close")}
            onclick={() => (ws.commandOpen = false)}
          >
            <Icon name="x" size={16} />
          </button>
        </div>
        <Command.List class="results">
          <Command.Viewport>
            {#if items.length}
              <Command.Group value="schedule">
                <Command.GroupHeading class="group-heading"
                  >{words.length
                    ? t("Schedule")
                    : t("Coming up")}</Command.GroupHeading
                >
                <Command.GroupItems>
                  {#each items as event (event.id)}
                    <Command.Item
                      value={"event-" + event.id}
                      class="item"
                      onSelect={() => openItem(event)}
                    >
                      <CourseTag name={courseOf(event)} size="sm" />
                      <span class="main">
                        <span class="title">{event.title}</span>
                        <span class="meta num"
                          >{event.kind === "class" ? "" : t("Due ")}{dayLabel(
                            event.date,
                            ws.today,
                          )}, {event.time}{event.location
                            ? ` · ${event.location}`
                            : ""}</span
                        >
                      </span>
                      <Icon
                        name={event.kind === "class"
                          ? "calendar-blank"
                          : "flag"}
                        size={14}
                        class="kind"
                      />
                    </Command.Item>
                  {/each}
                </Command.GroupItems>
              </Command.Group>
            {/if}
            {#if matchedMaterials.length}
              <Command.Group value="materials">
                <Command.GroupHeading class="group-heading"
                  >{t("Materials")}</Command.GroupHeading
                >
                <Command.GroupItems>
                  {#each matchedMaterials as { course, section, material } (`${course.id}-${material.id}`)}
                    {@const look = materialLook(material)}
                    <Command.Item
                      value={`material-${course.id}-${material.id}`}
                      class="item"
                      onSelect={() => openMaterial(course, material)}
                    >
                      <CourseTag name={course.name} size="sm" />
                      <span class="main">
                        <span class="title">{material.name}</span>
                        <span class="meta"
                          >{ws.classroomName(course.name)}{section
                            ? ` · ${section}`
                            : ""}</span
                        >
                      </span>
                      <Icon name={look.icon} size={14} class="kind" />
                    </Command.Item>
                  {/each}
                </Command.GroupItems>
              </Command.Group>
            {/if}
            {#if matchedAttendance.length}
              <Command.Group value="presensi">
                <Command.GroupHeading class="group-heading"
                  >{t("Presensi")}</Command.GroupHeading
                >
                <Command.GroupItems>
                  {#each matchedAttendance as course (course.id_kelas)}
                    {@const display = ws.attendanceName(course)}
                    <Command.Item
                      value={`presensi-${course.id_kelas}`}
                      class="item"
                      onSelect={() =>
                        run(
                          () =>
                            void goto(`/presensi?course=${course.id_kelas}`),
                        )}
                    >
                      <CourseTag name={course.nama_mk} size="sm" />
                      <span class="main">
                        <span class="title">{display.title}</span>
                        {#if display.code}<span class="meta"
                            >{display.code}</span
                          >{/if}
                      </span>
                      <Icon name="user-check" size={14} class="kind" />
                    </Command.Item>
                  {/each}
                </Command.GroupItems>
              </Command.Group>
            {/if}
            {#if visiblePages.length}
              <Command.Group value="pages">
                <Command.GroupHeading class="group-heading"
                  >{t("Go to")}</Command.GroupHeading
                >
                <Command.GroupItems>
                  {#each visiblePages as section (section.id)}
                    <Command.Item
                      value={"page-" + section.id}
                      class="item"
                      onSelect={() => run(() => void goto(section.href))}
                    >
                      <span class="lead-slot" aria-hidden="true"
                        ><Icon name={section.icon} size={16} /></span
                      >
                      <span class="main"
                        ><span class="title">{t(section.label)}</span><span
                          class="meta">{t(section.description)}</span
                        ></span
                      >
                      <span class="kbd-hint"
                        ><Kbd keys={["G", section.key]} /></span
                      >
                    </Command.Item>
                  {/each}
                </Command.GroupItems>
              </Command.Group>
            {/if}
            {#if visibleActions.length}
              <Command.Group value="actions">
                <Command.GroupHeading class="group-heading"
                  >{t("Actions")}</Command.GroupHeading
                >
                <Command.GroupItems>
                  {#each visibleActions as action (action.id)}
                    <Command.Item
                      value={"action-" + action.id}
                      class="item"
                      onSelect={() => run(action.run)}
                    >
                      <span class="lead-slot" aria-hidden="true"
                        ><Icon name={action.icon} size={16} /></span
                      >
                      <span class="main"
                        ><span class="title">{action.label}</span></span
                      >
                      {#if action.keys}<span class="kbd-hint"
                          ><Kbd keys={action.keys} /></span
                        >{/if}
                    </Command.Item>
                  {/each}
                </Command.GroupItems>
              </Command.Group>
            {/if}
            <Command.Empty class="empty">
              <Icon name="magnifying-glass" weight="duotone" size={28} />
              <span
                >{t("No results for “{query}”.", {
                  query: query.trim(),
                })}</span
              >
            </Command.Empty>
          </Command.Viewport>
        </Command.List>
      </Command.Root>
      <footer class="foot" class:demo-only={ws.demo}>
        <span class="foot-key"><Kbd keys={["↑", "↓"]} /> {t("Move")}</span>
        <span class="foot-key"><Kbd keys={["Enter"]} /> {t("Open")}</span>
        {#if ws.demo}<span class="sample">{t("Sample data")}</span>{/if}
      </footer>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  :global(.command) {
    display: flex;
    flex-direction: column;
    overflow: hidden !important;
  }
  .input {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: 3.25rem;
    padding: 0 var(--space-4);
    border-bottom: 1px solid var(--line);
    color: var(--fg-muted);
  }
  .input :global(input) {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--fg);
    font: 400 var(--text-base) / 1 var(--font-sans);
  }
  :global(.command .results) {
    max-height: min(26rem, 56dvh);
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: var(--space-1) var(--space-2) var(--space-2);
    scroll-padding-block: var(--space-6) var(--space-2);
  }
  :global(.command .group-heading) {
    padding: var(--space-3) var(--space-2) var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  :global(.command .item) {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 2.5rem;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    color: var(--fg);
    cursor: pointer;
  }
  :global(.command .item > .icon),
  .lead-slot {
    color: var(--fg-muted);
  }
  .lead-slot {
    display: inline-grid;
    place-items: center;
    flex: none;
    /* The small course tag's width, so every row's title shares a rail. */
    width: 2.0625rem;
  }
  :global(.command .item[data-selected]) {
    background: var(--hover);
  }
  :global(.command .item[data-selected] > .icon),
  :global(.command .item[data-selected]) .lead-slot {
    color: var(--fg);
  }
  .main {
    display: grid;
    flex: 1;
    min-width: 0;
  }
  .title,
  .meta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .title {
    font-size: var(--text-sm);
  }
  .meta {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  :global(.command .empty) {
    display: grid;
    justify-items: center;
    gap: var(--space-2);
    padding: var(--space-8) var(--space-4);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    text-align: center;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-2) var(--space-4);
    border-top: 1px solid var(--line);
    background: var(--surface-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .foot span {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
  }
  .sample {
    margin-inline-start: auto;
  }
  .kbd-hint {
    display: inline-flex;
    flex: none;
  }
  .close-btn {
    display: none;
    place-items: center;
    flex: none;
    width: 2.25rem;
    height: 2.25rem;
    margin-inline-end: calc(var(--space-2) * -1);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    cursor: pointer;
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .close-btn:hover {
    background: var(--hover);
    color: var(--fg);
  }
  @media (max-width: 47.99rem) {
    .kbd-hint,
    .foot .foot-key {
      display: none;
    }
    .close-btn {
      display: inline-grid;
    }
    .foot:not(.demo-only) {
      display: none;
    }
    /* With the keyboard up the app is only the height above it, so the
       results take what the window has left down to its margin rather
       than a share of the screen. */
    :global(.command [data-command-root]) {
      display: flex;
      flex: 0 1 auto;
      flex-direction: column;
      min-height: 0;
    }
    :global(.command .results) {
      flex: 0 1 auto;
      min-height: 0;
      max-height: 26rem;
    }
    .input,
    .foot {
      flex: none;
    }
  }
</style>
