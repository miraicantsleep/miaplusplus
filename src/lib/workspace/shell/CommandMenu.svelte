<script lang="ts">
  import { Command, Dialog } from "bits-ui";
  import { MediaQuery } from "svelte/reactivity";
  import { goto } from "$app/navigation";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { courseText } from "$lib/components/course/courses.svelte";
  import Icon, { type IconName } from "$lib/components/ui/Icon.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import type { Message } from "$lib/i18n/messages";
  import { android } from "$lib/platform";
  import { theme } from "$lib/styles/theme.svelte";
  import { updates } from "$lib/updates/updates.svelte";
  import { activityLabels, kindOf } from "../assignments/status";
  import type { AgendaEvent } from "../data";
  import { courseOf, dayLabel, endTimestamp } from "../display-format.svelte";
  import { courseHref, latestHref } from "../materials/courses";
  import {
    filterMaterials,
    lastChange,
    materialCount,
    materialLook,
    sectionTitle,
  } from "../materials/materials";
  import { materialAction, openMaterial } from "../materials/open.svelte";
  import { itemSummary } from "../materials/summary";
  import { liveTitle, openForCheckIn } from "../presensi/checkin";
  import { courseHref as attendanceHref } from "../presensi/courses";
  import { allowanceText } from "../presensi/presensi";
  import { getWorkspace, sections, type SectionId } from "../workspace.svelte";

  /**
   * Go anywhere, run any action, or find a class, a deadline or a material.
   * With nothing typed it is the app's map: every page and the few actions.
   */
  const ws = getWorkspace();
  let query = $state("");
  let input = $state<HTMLInputElement | null>(null);
  let pending: (() => void) | undefined;

  const phone = new MediaQuery("(max-width: 47.99rem)");
  const touch = new MediaQuery("(hover: none) and (pointer: coarse)");
  /** No keys to press, or no room to name them: the way out is a button. */
  const keyless = $derived(phone.current || touch.current);

  const words = $derived(
    query.toLocaleLowerCase().trim().split(/\s+/).filter(Boolean),
  );
  const typed = $derived(words.length > 0);
  const matches = (text: string) => {
    const value = text.toLocaleLowerCase();
    return words.every((word) => value.includes(word));
  };

  type Entry = {
    id: string;
    title: string;
    /** What it is or holds. */
    sub?: string;
    /** Leads with a course's tag, by its full name, or with an icon. */
    course?: string;
    icon?: IconName;
    keys?: string[];
    /** Shown when choosing it leaves the app or saves a file. */
    end?: IconName;
    /** A class or deadline that has passed, which steps back in ink. */
    over?: boolean;
    run: () => void;
  };

  type Place = {
    href: string;
    label: Message;
    icon: IconName;
    about: Message;
    /** What else a student may call it. */
    words?: string;
    keys?: string[];
  };
  /** The pages one press inside a section, which have no key of their own. */
  const inside: Partial<Record<SectionId, Place[]>> = {
    today: [
      {
        href: "/dashboard/announcements",
        label: "Announcements",
        icon: "megaphone",
        about: "What lecturers announced in Classroom",
      },
    ],
    schedule: [
      {
        href: "/schedule/exams",
        label: "Exams",
        icon: "clock-countdown",
        about: "UTS, UAS and special sessions",
        words: "ETS EAS",
      },
    ],
    materials: [
      {
        href: latestHref,
        label: "Latest materials",
        icon: "clock",
        about: "All courses, newest first",
      },
    ],
    record: [
      {
        href: "/record/transcript",
        label: "Transcript",
        icon: "article",
        about: "Every course and its grade",
      },
      {
        href: "/record/skem",
        label: "SKEM",
        icon: "seal-check",
        about: "SKEM credits and applications",
      },
    ],
  };
  /** What students call Presensi, whichever language the app is in. */
  const presensiWords = "presensi absen absensi attendance";
  const isNamed = ({ label, words = "" }: Place) =>
    matches(`${t(label)} ${label} ${words}`);
  const places = $derived(
    sections
      .flatMap((section): Place[] => [
        {
          href: section.href,
          label: section.label,
          icon: section.icon,
          about: section.description,
          words: section.id === "presensi" ? presensiWords : undefined,
          keys: ["G", section.key],
        },
        ...(inside[section.id] ?? []),
      ])
      // S2 and S3 students have no SKEM requirement.
      .filter((place) => place.label !== "SKEM" || ws.skemRequired !== false)
      .filter(({ label, about, words = "" }) =>
        matches(`${t(label)} ${label} ${t(about)} ${words}`),
      )
      // Typed by name it comes first: "skem" is SKEM, then Record with it in.
      .sort((a, b) => Number(isNamed(b)) - Number(isNamed(a)))
      .map((place): Entry => ({
        id: `page-${place.href}`,
        title: t(place.label),
        sub: t(place.about),
        icon: place.icon,
        keys: place.keys,
        run: () => void goto(place.href),
      })),
  );

  /** Typed for one course ("jk", "presensi jk"), or for every course's page
   *  once a word can hardly mean anything else ("presensi"). */
  const asksFor = (course: string, page: string) => {
    const name = course.toLocaleLowerCase();
    const kind = page.toLocaleLowerCase();
    return (
      matches(`${course} ${page}`) &&
      words.some(
        (word) =>
          name.includes(word) || (word.length > 4 && kind.includes(word)),
      )
    );
  };
  const coursePages = $derived.by((): Entry[] => {
    if (!typed) return [];
    const materials = (ws.courseMaterials?.courses ?? [])
      .filter((course) =>
        asksFor(ws.classroomText(course.name), `${t("Materials")} Materials`),
      )
      .map((course): Entry => {
        const count = materialCount(course);
        return {
          id: `materials-${course.id}`,
          title: ws.classroomName(course.name),
          sub: `${t("Materials")} · ${
            count
              ? itemSummary(count, lastChange([course]), ws.today)
              : t("Nothing posted yet")
          }`,
          course: ws.classroomIdentity(course.name),
          run: () => void goto(courseHref(course)),
        };
      });
    const attendance = (ws.attendanceCourses ?? [])
      .map((course) => ({ course, ...ws.attendanceName(course) }))
      .filter(({ course, title, code }) =>
        asksFor(courseText(course.nama_mk, title, code), presensiWords),
      )
      .map(({ course, title, code }): Entry => {
        const risk = ws.attendanceRisks.find(
          (item) => item.course === course,
        )?.risk;
        return {
          id: `presensi-${course.id_kelas}`,
          title,
          sub: [
            t("Presensi"),
            code,
            risk && risk.rate !== null && allowanceText(risk, locale.language),
          ]
            .filter(Boolean)
            .join(" · "),
          course: course.nama_mk,
          run: () => void goto(attendanceHref(course)),
        };
      });
    return [...materials, ...attendance];
  });

  /** What is still to come first, then what has passed, newest first. */
  const events = $derived.by((): Entry[] => {
    if (!typed) return [];
    const kind = (event: AgendaEvent): Message =>
      event.kind === "class" ? "Class" : activityLabels[kindOf(event)];
    const when = (event: AgendaEvent) =>
      event.dateless
        ? t("No due date")
        : `${dayLabel(event.date, ws.today)}, ${event.time}`;
    const found = (event: AgendaEvent) =>
      matches(
        [
          event.title,
          courseText(courseOf(event), event.course, event.sourceCourse),
          t(kind(event)),
          kind(event),
          event.kind === "deadline" ? `${t("Deadline")} deadline due` : "",
          event.location,
          ...(event.lecturers ?? []),
          when(event),
        ].join(" "),
      );
    const dated = ws.nearEvents.filter(found);
    const over = (event: AgendaEvent) => endTimestamp(event) < ws.now;
    return [
      ...dated.filter((event) => !over(event)),
      ...ws.datelessDeadlines.filter(found),
      ...dated.filter(over).reverse(),
    ]
      .slice(0, 30)
      .map((event) => ({
        id: `event-${event.id}`,
        title: event.title,
        sub: [
          t(kind(event)),
          when(event),
          event.kind === "class" ? event.location : event.course,
        ]
          .filter(Boolean)
          .join(" · "),
        course: courseOf(event),
        over: !event.dateless && over(event),
        run: () => ws.openEvent(event),
      }));
  });

  const materials = $derived.by((): Entry[] => {
    if (!typed) return [];
    // A course found by its name is listed as a page already, so only the
    // materials that match by themselves follow.
    const found = filterMaterials(
      ws.courseMaterials?.courses ?? [],
      query,
      (course) => {
        const text = ws.classroomText(course.name);
        return matches(text) ? "" : text;
      },
    );
    return found
      .flatMap((course) =>
        course.sections.flatMap((section) =>
          section.materials.map((material) => ({ course, section, material })),
        ),
      )
      .slice(0, 8)
      .map(({ course, section, material }): Entry => {
        const action = materialAction(ws, material);
        return {
          id: `material-${course.id}-${material.id}`,
          title: material.name,
          sub: [
            t(materialLook(material).label),
            sectionTitle(section),
            ws.classroomName(course.name),
          ]
            .filter(Boolean)
            .join(" · "),
          course: ws.classroomIdentity(course.name),
          end:
            action === "download"
              ? "download-simple"
              : action === "browse"
                ? "arrow-square-out"
                : undefined,
          run: () =>
            action
              ? openMaterial(ws, material, course.id, null)
              : void goto(courseHref(course)),
        };
      });
  });

  type Action = Pick<Entry, "id" | "title" | "icon" | "keys" | "run"> & {
    hidden?: boolean;
  };
  const actions = $derived(
    (
      [
        {
          id: "check-in",
          title: t("Check in to {course}", {
            course: ws.live ? liveTitle(ws.live, locale.language, true) : "",
          }),
          icon: "user-check",
          hidden: !openForCheckIn(ws.live),
          run: () => (ws.checkInOpen = true),
        },
        {
          id: "refresh",
          title: t("Refresh data"),
          icon: "arrows-clockwise",
          hidden: !ws.canRefresh,
          run: () => void ws.refresh(),
        },
        {
          id: "reconnect",
          title: t("Reconnect services"),
          icon: "plugs-connected",
          hidden: !ws.failedApps.length,
          run: () => ws.reconnect(),
        },
        {
          id: "sidebar",
          title: ws.sidebarCollapsed
            ? t("Expand sidebar")
            : t("Collapse sidebar"),
          icon: "sidebar-simple",
          keys: ["["],
          hidden: phone.current || ws.railOnly,
          run: () => ws.toggleSidebar(),
        },
        {
          id: "theme-light",
          title: t("Use light appearance"),
          icon: "sun",
          hidden: theme.preference === "light",
          run: () => theme.set("light"),
        },
        {
          id: "theme-dark",
          title: t("Use dark appearance"),
          icon: "moon",
          hidden: theme.preference === "dark",
          run: () => theme.set("dark"),
        },
        {
          id: "theme-system",
          title: t("Match system appearance"),
          icon: "desktop",
          hidden: theme.preference === "system",
          run: () => theme.set("system"),
        },
        {
          id: "about",
          title: t("About MIA++"),
          icon: "info",
          run: () => updates.show(),
        },
        {
          id: "updates",
          title:
            updates.phase.kind === "ready"
              ? android
                ? t("Update now")
                : t("Restart to update")
              : t("Check for updates"),
          icon: "download-simple",
          hidden: updates.phase.kind === "unsupported",
          run: () => {
            if (updates.phase.kind === "ready") void updates.restart();
            else updates.show(true);
          },
        },
        {
          id: "shortcuts",
          title: t("Show keyboard shortcuts"),
          icon: "keyboard",
          keys: ["?"],
          hidden: touch.current,
          run: () => (ws.shortcutsOpen = true),
        },
        ws.demo
          ? {
              id: "leave",
              title: t("Leave sample workspace"),
              icon: "door-open",
              run: () => void goto("/login"),
            }
          : {
              id: "logout",
              title: t("Log out"),
              icon: "sign-out",
              run: () => (ws.logoutOpen = true),
            },
      ] satisfies Action[]
    ).filter((action: Action) => !action.hidden && matches(action.title)),
  );

  const groups = $derived(
    [
      {
        id: "places",
        title: t("Go to"),
        entries: [...places, ...coursePages],
      },
      { id: "schedule", title: t("Schedule"), entries: events },
      { id: "materials", title: t("Materials"), entries: materials },
      { id: "actions", title: t("Actions"), entries: actions as Entry[] },
    ].filter((group) => group.entries.length),
  );
  /** A search that finds nothing has not looked through everything. */
  const partial = $derived(
    !ws.calendarReady || !ws.courseMaterials || !ws.attendanceCourses,
  );
  /** Something that could still match is on its way. */
  const waiting = $derived(
    typed &&
      (ws.materialsLoading ||
        ws.attendanceLoading ||
        ws.classesLoading ||
        ws.deadlinesLoading),
  );

  /** Closes first: only one thing is open over a page at a time. */
  function run(action: () => void) {
    pending = action;
    ws.commandOpen = false;
  }

  $effect(() => {
    if (!ws.commandOpen) query = "";
  });
  // Materials and Presensi load on first use; a search is one.
  $effect(() => {
    if (ws.commandOpen && typed) {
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
    <Dialog.Content
      class={[
        "ui-dialog top command",
        !typed && "map",
        // Only arrow keys need a first row to start from; a finger picks its own.
        !typed && touch.current && "unmarked",
      ]}
      style="--dialog-width: 44rem"
      onOpenAutoFocus={(event) => {
        event.preventDefault();
        input?.focus();
      }}
    >
      <Dialog.Title class="sr-only">{t("Search")}</Dialog.Title>
      <Dialog.Description class="sr-only"
        >{t(
          "Go to a page, run an action, or find a class or deadline.",
        )}</Dialog.Description
      >
      <!-- Without its vim keys, so Ctrl+K closes the menu it opened. -->
      <Command.Root
        shouldFilter={false}
        vimBindings={false}
        loop
        label={t("Search")}
      >
        <div class="field">
          <span class="row-lead">
            {#if keyless}
              <button
                type="button"
                class="icon-btn back tap"
                aria-label={t("Close")}
                onclick={() => (ws.commandOpen = false)}
              >
                <Icon name="arrow-left" size={24} />
              </button>
            {:else}
              <Icon name="magnifying-glass" size={24} />
            {/if}
          </span>
          <Command.Input
            bind:ref={input}
            bind:value={query}
            placeholder={t("Search classes, tasks, materials…")}
            enterkeyhint="go"
          />
          {#if query}
            <button
              type="button"
              class="icon-btn clear tap"
              aria-label={t("Clear search")}
              onclick={() => {
                query = "";
                input?.focus();
              }}
            >
              <Icon name="x" size={20} />
            </button>
          {/if}
          {#if !keyless}
            <button
              type="button"
              class="icon-btn esc"
              aria-label={t("Close")}
              onclick={() => (ws.commandOpen = false)}
              ><Kbd keys={["Esc"]} /></button
            >
          {/if}
        </div>
        <div class="results">
          <Command.List aria-label={t("Search results")}>
            <Command.Viewport>
              {#each groups as group (group.id)}
                <Command.Group value={group.id} class="group">
                  <Command.GroupHeading class="group-heading"
                    >{group.title}</Command.GroupHeading
                  >
                  <Command.GroupItems>
                    {#each group.entries as entry (entry.id)}
                      <Command.Item
                        value={entry.id}
                        class="item"
                        onSelect={() => run(entry.run)}
                      >
                        <span class="row-lead" aria-hidden="true">
                          {#if entry.course}
                            <CourseTag name={entry.course} />
                          {:else if entry.icon}
                            <Icon name={entry.icon} size={24} />
                          {/if}
                        </span>
                        <span class="row-main">
                          <span class="row-title" class:over={entry.over}
                            >{entry.title}</span
                          >
                          {#if entry.sub}
                            <span class="row-sub num">{entry.sub}</span>
                          {/if}
                        </span>
                        {#if entry.end}
                          <Icon name={entry.end} size={20} class="end" />
                        {:else if entry.keys && !keyless}
                          <Kbd keys={entry.keys} />
                        {/if}
                      </Command.Item>
                    {/each}
                  </Command.GroupItems>
                </Command.Group>
              {/each}
            </Command.Viewport>
          </Command.List>
          {#if waiting}
            <p class="note" role="status">
              <Spinner size={20} />{t("Loading…")}
            </p>
          {:else if !groups.length}
            <p class="note" role="status">
              {t("No results for “{query}”.", { query: query.trim() })}
              {#if partial}
                {t(
                  "Some services have not loaded, so something may be missing.",
                )}
              {/if}
            </p>
          {/if}
        </div>
      </Command.Root>
      {#if !keyless}
        <footer class="foot">
          <span><Kbd keys={["↑", "↓"]} />{t("Move")}</span>
          <span><Kbd keys={["Enter"]} />{t("Open")}</span>
        </footer>
      {/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  :global(.ui-dialog.command),
  :global(.command > [data-command-root]) {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  :global(.command > [data-command-root]) {
    min-height: 0;
  }
  /* The field keeps to the lines of the list under it. */
  .field {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    height: 4rem;
    padding-inline: var(--inset);
    border-bottom: 1px solid var(--line);
    color: var(--fg-muted);
  }
  .field :global(input) {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--fg);
    font: 400 var(--text-md) / 1.4 var(--font-sans);
    text-overflow: ellipsis;
  }
  /* The arrow and the cross stand on the inset; what can be pressed around
     them reaches past. */
  .back {
    margin-inline-start: calc((1.5rem - var(--control-md)) / 2);
  }
  .clear {
    margin-inline-end: calc((1.25rem - var(--control-md)) / 2);
  }
  .esc {
    width: auto;
    padding-inline: var(--space-2);
    margin-inline-end: calc(var(--space-2) * -1);
  }
  .results {
    flex: 0 1 auto;
    min-height: 0;
    padding: 0 var(--space-2) var(--space-2);
    overflow-y: auto;
    overscroll-behavior: contain;
    scroll-padding-block: var(--space-2);
  }
  :global(.command .group + .group) {
    margin: var(--space-2) calc(var(--space-2) * -1) 0;
    padding-inline: var(--space-2);
    border-top: 1px solid var(--line);
  }
  /* A row is highlighted inside the frame, so its own padding is what is
     left of the inset. */
  :global(.command :is(.item, .group-heading)) {
    padding-inline: calc(var(--inset) - var(--space-2));
  }
  :global(.command .group-heading) {
    padding-block: var(--space-4) var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  :global(.command .item) {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 3rem;
    padding-block: var(--space-1-5);
    border-radius: var(--radius-sm);
    cursor: pointer;
    user-select: none;
  }
  :global(.command:not(.unmarked) .item[data-selected]),
  :global(.command .item:active) {
    background: var(--hover);
  }
  :global(.command:not(.unmarked) .item[data-selected]) .row-lead {
    color: var(--fg);
  }
  :global(.command .item > .end) {
    color: var(--fg-faint);
  }
  .row-title {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .over {
    color: var(--fg-muted);
  }
  .row-sub {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The map is one line a page where there is room: its name, then what it
     holds. */
  @media (min-width: 48rem) {
    :global(.command.map) .row-main {
      display: flex;
      align-items: baseline;
      gap: var(--space-3);
    }
    :global(.command.map) .row-title:not(:last-child) {
      flex: 0 0 11rem;
    }
  }
  .note {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    margin: 0;
    padding: var(--space-10) var(--space-4);
    color: var(--fg-muted);
    font-size: var(--text-base);
    overflow-wrap: anywhere;
    text-align: center;
  }
  .foot {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-5);
    padding: var(--space-2-5) var(--inset);
    border-top: 1px solid var(--line);
    background: var(--surface-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .foot span {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  /* A phone gives the menu the whole screen, which the app already keeps
     above the keyboard. The field takes the place of the top bar. */
  @media (max-width: 47.99rem) {
    :global(.ui-dialog.top.command) {
      inset: 0;
      width: auto;
      max-height: none;
      padding-top: env(safe-area-inset-top);
      translate: none;
      border: 0;
      border-radius: 0;
      box-shadow: none;
    }
    :global(.ui-dialog.command[data-state="open"]) {
      animation-name: overlay-in;
    }
    :global(.ui-dialog.command[data-state="closed"]) {
      animation-name: overlay-out;
    }
    :global(.command > [data-command-root]),
    .results {
      flex: 1;
    }
    .results {
      padding-bottom: calc(var(--space-2) + env(safe-area-inset-bottom));
    }
    .field {
      height: var(--topbar-height);
    }
    .field :global(input) {
      font-size: var(--text-base);
    }
  }
</style>
