---
name: MIA++
description: A graphite workspace that runs an ITS student's day as a departures board.
colors:
  bg: "oklch(0.992 0.002 265)"
  bg-sidebar: "oklch(0.971 0.003 265)"
  surface: "oklch(1 0 0)"
  surface-2: "oklch(0.968 0.003 265)"
  hover: "oklch(0.948 0.004 265)"
  active: "oklch(0.928 0.005 265)"
  line: "oklch(0.915 0.004 265)"
  line-strong: "oklch(0.865 0.005 265)"
  control-edge: "oklch(0.63 0.01 265)"
  fg: "oklch(0.205 0.008 265)"
  fg-muted: "oklch(0.475 0.012 265)"
  fg-faint: "oklch(0.62 0.01 265)"
  primary: "oklch(0.225 0.008 265)"
  primary-hover: "oklch(0.32 0.01 265)"
  primary-on: "oklch(0.99 0.002 265)"
  accent: "oklch(0.55 0.16 258)"
  accent-ink: "oklch(0.5 0.16 258)"
  accent-soft: "oklch(0.962 0.022 255)"
  accent-on: "oklch(1 0 0)"
  ring: "oklch(0.58 0.15 258)"
  danger: "oklch(0.53 0.19 25)"
  danger-on: "oklch(1 0 0)"
  danger-soft: "oklch(0.963 0.022 20)"
  warning: "oklch(0.52 0.11 80)"
  warning-soft: "oklch(0.968 0.04 85)"
  success: "oklch(0.5 0.12 155)"
  success-soft: "oklch(0.963 0.03 155)"
typography:
  display:
    fontFamily: "Geist Serif, ui-serif, Georgia, Times New Roman, serif"
    fontSize: "2.25rem"
    fontWeight: 400
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  heading:
    fontFamily: "Geist Serif, ui-serif, Georgia, Times New Roman, serif"
    fontSize: "1.75rem"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "-0.015em"
  lead:
    fontFamily: "Geist Serif, ui-serif, Georgia, Times New Roman, serif"
    fontSize: "1.75rem"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "-0.015em"
  card-name:
    fontFamily: "Geist Serif, ui-serif, Georgia, Times New Roman, serif"
    fontSize: "1.375rem"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "-0.015em"
  standing:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "2.25rem"
    fontWeight: 600
    lineHeight: 1.12
    letterSpacing: "-0.025em"
    fontFeature: "tnum"
  figure:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1.75rem"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  title:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1.0625rem"
    fontWeight: 600
    lineHeight: 1.25
    letterSpacing: "-0.011em"
  time:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1.0625rem"
    fontWeight: 600
    lineHeight: 1.25
    letterSpacing: "-0.01em"
    fontFeature: "tnum"
  body:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.5
  name:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 500
    lineHeight: 1.4
  control:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 500
    lineHeight: 1
  second:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.4
  meta:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.5
  mark:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 500
    lineHeight: 1
  plate:
    fontFamily: "Geist Mono, ui-monospace, SFMono-Regular, Consolas, Liberation Mono, monospace"
    fontSize: "0.8125rem"
    fontWeight: 500
    lineHeight: 1.2
  code:
    fontFamily: "Geist Mono, ui-monospace, SFMono-Regular, Consolas, Liberation Mono, monospace"
    fontSize: "0.8125rem"
    fontWeight: 600
    lineHeight: 1
    letterSpacing: "0.02em"
  keycap:
    fontFamily: "Geist Mono, ui-monospace, SFMono-Regular, Consolas, Liberation Mono, monospace"
    fontSize: "0.6875rem"
    fontWeight: 500
    lineHeight: 1
rounded:
  2xs: "0.125rem"
  xs: "0.375rem"
  sm: "0.5rem"
  md: "0.625rem"
  lg: "1rem"
  pill: "999px"
spacing:
  "0-5": "0.125rem"
  "1": "0.25rem"
  "1-5": "0.375rem"
  "2": "0.5rem"
  "2-5": "0.625rem"
  "3": "0.75rem"
  "4": "1rem"
  "5": "1.25rem"
  "6": "1.5rem"
  "8": "2rem"
  "10": "2.5rem"
  "12": "3rem"
  "16": "4rem"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-on}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2.25rem"
    padding: "0 0.75rem"
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2.25rem"
    padding: "0 0.75rem"
  button-secondary-hover:
    backgroundColor: "{colors.hover}"
  button-ghost:
    textColor: "{colors.fg-muted}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2.25rem"
    padding: "0 0.75rem"
  button-ghost-hover:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.fg}"
  button-danger:
    backgroundColor: "{colors.danger}"
    textColor: "{colors.danger-on}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2.25rem"
    padding: "0 0.75rem"
  button-large:
    typography: "{typography.name}"
    rounded: "{rounded.md}"
    height: "2.75rem"
    padding: "0 1.25rem"
  button-small:
    typography: "{typography.meta}"
    rounded: "{rounded.sm}"
    height: "2rem"
    padding: "0 0.625rem"
  icon-button:
    textColor: "{colors.fg-muted}"
    rounded: "{rounded.sm}"
    size: "2.25rem"
  icon-button-hover:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.fg}"
  segmented-track:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.md}"
    height: "2.25rem"
    padding: "0.1875rem"
  segmented-option-selected:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "1.875rem"
    padding: "0 0.75rem"
  toggle-chip:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg-muted}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2.25rem"
    padding: "0 0.75rem 0 0.625rem"
  badge-neutral:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.fg-muted}"
    rounded: "{rounded.xs}"
    height: "1.75rem"
    padding: "0 0.5rem"
  badge-accent:
    backgroundColor: "{colors.accent-soft}"
    textColor: "{colors.accent-ink}"
    rounded: "{rounded.xs}"
    height: "1.75rem"
    padding: "0 0.5rem"
  badge-small:
    typography: "{typography.mark}"
    rounded: "{rounded.xs}"
    height: "1.5rem"
    padding: "0 0.375rem"
  search-field:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2.25rem"
    padding: "0 0.75rem"
  nav-item:
    textColor: "{colors.fg-muted}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2.75rem"
    padding: "0 0.625rem"
  nav-item-current:
    backgroundColor: "{colors.active}"
    textColor: "{colors.fg}"
  course-tag:
    typography: "{typography.code}"
    rounded: "{rounded.xs}"
    width: "3.25rem"
    height: "1.75rem"
    padding: "0 0.375rem"
  room-plate:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.plate}"
    rounded: "{rounded.xs}"
    height: "1.75rem"
    padding: "0.125rem 0.5rem"
  list-frame:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.lg}"
  list-row:
    textColor: "{colors.fg}"
    typography: "{typography.name}"
    padding: "1rem 1.5rem"
  list-row-hover:
    backgroundColor: "{colors.hover}"
  list-band:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.fg}"
    padding: "0.75rem 1.5rem"
  departure-row-next:
    backgroundColor: "{colors.accent-soft}"
  tooltip:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-on}"
    rounded: "{rounded.sm}"
    padding: "0.375rem 0.625rem"
  panel:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.lg}"
    padding: "1.5rem"
  overlay:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.lg}"
---

# Design System: MIA++

## Overview

**Creative North Star: "The Day as a Departures Board"**

MIA++ reads like a station board for a student's day. Classes and deadlines run as rows of time, course line, room plate and live status; the next departure is lit in the accent blue, and the day is drawn to scale above the board with a live now cursor. Today, Schedule, Assignments, Materials, Presensi and Record all reuse the same parts: course tags, mono plates, the accent, and one frame with hairlines on graphite.

The world is quiet and set in large type. A page answers one question, and the details are a press away on a page of their own. Graphite neutrals sit at hue 265 with almost no chroma, the sidebar sits one tone deeper than the content, and primary actions are set in ink. Colour has few jobs: the accent for now, next, focus and selection; a course's colour in its tag, its meeting marks and its small blocks; and three status colours. No large box is tinted in a course colour, and no gradient or colour is there as decoration.

Frontmatter values are the light theme on a desktop. [tokens.css](src/lib/styles/tokens.css) redefines the same names for dark (`data-theme="dark"`, chosen as System, Light or Dark), `prefers-contrast: more` and `forced-colors`, and changes a few sizes on phones and under a finger. [check-design-tokens.mjs](scripts/check-design-tokens.mjs) verifies 424 contrast pairs across light, dark and both high-contrast themes (`bun run check:design`). The live catalog is `/design-system` ([+page.svelte](src/routes/design-system/+page.svelte)).

The styles are four plain files and no utility classes. [reset.css](src/lib/styles/reset.css) takes away what browsers add, [tokens.css](src/lib/styles/tokens.css) holds the values, [app.css](src/lib/styles/app.css) holds the shared classes and the motion grammar, and [overlays.css](src/lib/styles/overlays.css) draws dialogs, sheets, menus and tooltips; toasts are at the end of app.css. Everything else is scoped in its component.

**Key Characteristics:**
- Graphite, flat and hairline-separated, with the sidebar one tone deeper.
- One calm accent blue (hue 258) for now, next, focus and selection.
- Twelve muted course lines: one hue and one short code per course, everywhere.
- One thing per page, in large type: 15px names, 28px page titles.
- One frame for every list and figure, and two lines that run down the page: the inset and the keyline.
- Geist for UI, Geist Serif for page titles and the item in view, Geist Mono for plates and keys, tabular figures for every time.
- Time drawn to scale: ribbon segments, timeline bars and grid blocks sit at their real start and length, and grow there from their start edge.
- Honest data state: sample, connecting, stale and failed are always visible.

## Colors

Graphite carries the structure; colour is spent only on the accent, status and course lines.

### Primary
- **Ink** (`primary`, `primary-hover`, `primary-on`): primary buttons, tooltips, the skip link and checked toggle boxes. Near-black in light and near-white in dark, never a hue.

### Secondary
- **Accent Blue** (`accent`; `accent-ink` for text, `accent-soft` for row tints, `ring` for focus): a calm blue at hue 258 (256 in dark, where `accent-on` is a deep blue-black). It marks the now line and its time label, the row or block that is on or next, the On now and Next chips, an open check-in, today's date in the calendar, what is due within 24 hours, an exam within three days, the latest point of the IPS chart, the text caret, `::selection` and the focus ring. A chosen place, tab or view is ink on a neutral tone, not blue.

### Tertiary
- **Course Lines** (derived, not fixed tokens): twelve muted hues from [palette.ts](src/lib/components/course/palette.ts), in slot order 210, 150, 340, 290, 190, 0, 130, 315, 170, 235, 110 and 85. The first nine run at full line chroma; slot 10 (235) is a muted slate at 0.6, and the warm yellows that close the set run at 0.85 (110) and 0.7 (85). Hues 20–70 and the accent's blue (240–275) are left out, so a course never reads as a state. Tones are computed in CSS from the hue and the theme variables `--cf-*`, `--ce-*`, `--ci-*` and `--cs-*` in [tokens.css](src/lib/styles/tokens.css), so no course colour is written out as a literal. Each line has four tones: solid (tags, attended meetings), and fill, edge and ink (the small blocks of the calendar and the day ribbon, and deadline flags). An element takes its line from the `.course-tone` class plus `--h`/`--cc` from `lineStyle(name)`.
- **Status** (`danger`, `warning`, `success`, each with a `-soft` tint): warning is a dark gold at hue 80, for a draft, services that need attention, and one or no absences left. Danger is for a course below the attendance minimum, a missed meeting, an assignment that passed without being submitted, an IPS that fell, errors and the log-out button. Success is for submitted, present, an IPS that rose, and connected.

### Neutral
- **Window** (`bg`), **Sidebar** (`bg-sidebar`, one step deeper), **Raised** (`surface`: frames, controls, overlays), **Sunken** (`surface-2`: bands, strips, grid heads, the ribbon track, dialog footers).
- **Hover** (`hover`, also the track of a segmented control and a pressed row) and **Selected** (`active`, the sliding sidebar marker).
- **Hairline** (`line`) for dividers and frame edges, **Divider** (`line-strong`) for secondary buttons, chips and plates, **Control Edge** (`control-edge`, 3:1) for inputs and check boxes.
- **Text** (`fg`), **Secondary Text** (`fg-muted`, 4.5:1 on every neutral), **Faint** (`fg-faint`, separators, arrows and marks only, never words).

### Named Rules
**The One Accent Rule.** Blue means now, next, focus or selection. It never decorates, never marks a category or a place and never fills a primary button.

**The Line Rule.** A course keeps one hue and one code on every surface. Hues are handed out in name order, so up to twelve courses on screen never collide; course hues never carry status, and status colours never mark a course.

**The Small Colour Rule.** A course's colour stays in its tag, its meeting marks, its flags and the small blocks of the calendar and the day ribbon. A class that fills the width of a page, as in the Day view, is a neutral box with a tag, because a large tint shouts over the words in it.

**The Ink Action Rule.** The strongest action on a screen is ink, not colour.

**The Attendance Colour Rule.** One absence left or none is amber; only a course below the minimum is red, because only that one cannot be put right.

## Typography

**Display Font:** Geist Serif (self-hosted, one 400 weight, with ui-serif and Georgia fallbacks)
**Body Font:** Geist (self-hosted variable, with ui-sans-serif and system-ui fallbacks)
**Label/Mono Font:** Geist Mono (self-hosted variable, with ui-monospace and Consolas fallbacks)

**Character:** One neutral grotesque at 400–600 does the work. The mono is a material, used like an engraved plate. Geist Serif, from the same family, gives page titles and the item in view a calmer voice; it has one weight and is never bolded.

### Hierarchy
- **Display** (Geist Serif 400, 36px): the sign-in headline; 28px on a phone.
- **Heading** (Geist Serif 400, 28px, 1.2): the page's name, at every width.
- **Lead** (Geist Serif 400, 28px, 1.2): the one item in view, in the Today lead and as a sheet's title.
- **Card Name** (Geist Serif 400, 22px, 1.2): the course names on Materials cards, and the class in the check-in dialog.
- **Standing** (600, 36px, tabular): the one figure a page is about, the IPK in Record and the absences left on a course's page.
- **Figure** (600, 28px, tabular): countdowns and SKS; 22px for the dates of the calendar and the countdown on a phone.
- **Title** (600, 17px): section headings and dialog titles; **Time** is the same size, tabular, for start times on a board, and 15px when the list folds.
- **Body** (400, 15px, 1.5): default text; **Name** is the same size at 500, for the title of a row.
- **Control** (500, 14px): buttons, fields, nav items and segmented options.
- **Second Line** (400, 14px, 1.4): what stands under a row's name.
- **Meta** (400, 13px): end times, table heads, tooltips and the quieter side column of Today.
- **Mark** (500, 12px): small badges, counts and chart labels.
- **Plate** (Geist Mono 500, 13px, and 12px small): room plates. **Code** (Geist Mono 600, 13px, and 11px small) is a course's code. **Keycap** (Geist Mono 500, 11px) is a key.

Sans headings use 600 weight, 1.25 line height, -0.011em tracking and balanced wrapping. The scale is fixed rem (11/12/13/14/15/17/22/28/36) and never fluid. With a mouse in a window of 48rem or more it is half a step smaller (11/11.5/12.5/13.5/14.5/16.5/21/26/34), and controls, tags, insets, section gaps and the sidebar shrink with it (tokens.css); the sizes named here are the touch ones. The labels of the phone's tab bar are 11px, the one size under the scale, so that six words fit on the narrowest phones.

### Named Rules
**The Tabular Clock Rule.** Every time, date, count and figure uses tabular numerals (`<time>` or `.num`), so columns of times line up like a board.

**The Plate Rule.** In the interface, Geist Mono appears only on plates, course codes and keycaps. Grade letters are set as plates, and code in a Classroom page keeps the mono.

**The Serif Title Rule.** Geist Serif, at 400 only, names the page, the one item in view and the courses on Materials; figures, labels and controls stay in Geist.

## Layout

- **Page:** starts beside the sidebar and is at most `--page-width` (128rem) wide, Today 96rem. The header, the toolbar and `.page-body` all pad by `--page-edge` (the gutter, `--page-gutter`: 32px, 16px on phones) and `--page-end` (the gutter, or what the width leaves), so they share both edges. Only Schedule always uses the whole window, and a Classroom page is read in a centred 48rem column.
- **One thing per page:** a list never stands beside a panel with the details of its rows. A course has a page of its own in Materials and in Presensi, with a dropdown in its heading to switch course ([CourseSwitcher.svelte](src/lib/components/course/CourseSwitcher.svelte)), and one item is a peek in a sheet.
- **Two columns** (`.split`): what the page is about, and what stands beside it, 19–21rem wide, where the split itself is at least 64rem wide; Today's stands beside from 58rem, so the window the app opens with shows both. Otherwise one follows the other.
- **Groups:** `.page-body` and `.split` part their groups by `--section-gap` (32px, 40px on phones). Inside a `.section` the heading stands 12px above what it holds.
- **Frames:** what a frame holds stands `--inset` (24px, 16px on phones) from its edge, and names start `--keyline` (64px, 56px on phones) after that. A time, a tag or an icon stands in between; a list led by icons alone (`.icons`) has a closer keyline of 40px. Bands, strips, dialogs, sheets and the command menu keep the same inset.
- **Rows:** a row pads 16px above and below (`--row-pad`, 9px with a mouse), and its first two lines are 44px tall, so its tag, its end and its arrow are centred on those. More lines make it taller from there.
- **Fold:** a list folds at 42rem of its own width (`@container rows`), because it may stand in a narrow column of a wide window. Words marked `.wide-only` are then only read out: the tag says which course, and the tint says what is on or next. A folded row carries at most one status badge; a time left may stand beside it.
- **Shell:** a sticky 16.5rem sidebar that collapses with `[` to a 4.5rem icon rail; between 48rem and 64rem it is always the rail. The page's name scrolls away, and its toolbar, where it has one, stays at the top ([PageHeader.svelte](src/lib/workspace/shell/PageHeader.svelte)).
- **Phones** (below 48rem): a 3.5rem top bar (brand, search, account) and a fixed bottom bar with the six places take over ([MobileNav.svelte](src/lib/workspace/shell/MobileNav.svelte)). Frames stay rounded inside the 16px margin; only the calendar drawn on hours runs from edge to edge. A page has one line of controls at its top: Schedule folds its views and filters into one menu, and Assignments opens its filters from a button.
- The layout works at 360px.

### Named Rules
**The Two Lines Rule.** Everything in a frame starts on the inset or on the keyline, so times and tags run down one line and names down another. A page's groups are parted by `--section-gap`; a quieter column sets that token rather than a gap of its own.

**The Own Width Rule.** A list folds by its own width, not by the screen's, so it reads the same in a side column as on a phone. The screen's width decides the shell, the margins and what a phone leaves out.

## Elevation & Depth

The page is flat. Depth comes from tonal steps (window, the deeper sidebar, raised frames, sunken bands) and 1px hairlines. Full shadows belong to what floats above the page. The dark theme uses deeper black shadows with a faint inset light edge. Beside the shell, a stuck toolbar lets the page through a little with a blur; on phones it is solid.

### Shadow Vocabulary
- **Seat** (`--shadow-xs`): a 1px seat under primary and secondary buttons, the segmented thumb, the sidebar search field and ribbon flags.
- **Popover** (`--shadow-popover`): tooltips, menus, toasts and the card over a point of the IPS chart.
- **Dialog** (`--shadow-dialog`): dialogs, side sheets and the command menu, over `--scrim`. A phone's bottom sheet has only a line.

### Named Rules
**The Grounded Page Rule.** Frames, boards and grids never cast a shadow. Anything that does not float is separated by a hairline or a tone.

## Shapes

Six radii: `2xs` 2px (bars and thin marks), `xs` 6px (tags, plates, badges, keycaps, ribbon segments), `sm` 8px (buttons, inputs, nav items, chips, calendar blocks), `md` 10px (menus, notices, the segmented track, large buttons, toasts, lit rows on the page), `lg` 16px (frames, dialogs, sheets) and `pill` (meters, flags and today's date). Borders are 1px hairlines, and keycaps have a 1.5px bottom edge. Recurring geometry: the to-scale block, the round deadline flag with a stem, the upright meeting mark, and 135° hatching over time already past.

## Components

All primitives live in [src/lib/components/ui](src/lib/components/ui); course parts are in [src/lib/components/course](src/lib/components/course). Shared classes are in [app.css](src/lib/styles/app.css).

### Buttons
- **Shape:** 8px radius (10px at `lg`), with heights of 32, 36 and 44px for `sm`, `md` and `lg`. Under a finger `sm` and `md` are 36 and 40px.
- **Width:** a button is as wide as its words. On phones the actions of a sheet, a dialog or the sign-in page share the width, and the main action of the event sheet takes all of it.
- **Variants:** primary (ink, seat shadow), secondary (the default: raised surface, Divider border), ghost (muted text) and danger (log out). Hover and press move to `primary-hover` or the Hover tint. A press scales the button to 0.98, disabled is 50% opacity, and `loading` swaps the icon for a spinner with `aria-busy`.
- **IconButton:** a square button without a box (`.icon-btn`), in the same three heights. Its required label is also its tooltip, which shows any shortcut keys.
- **Reach:** `.tap` adds an invisible reach of 48px (`--target-touch`) around a control under a coarse pointer.

**The Slim Control Rule.** Controls are drawn slim and pressed wide: the drawn size says how much a control matters, and `.tap` gives the finger its 48px.

**The No Stuck Hover Rule.** A hover style on something that stays on screen after a press sits behind `@media (hover: hover)`, because a finger leaves the hover behind. The press itself uses `:active`.

### Chips
- **Segmented:** single choice as a radio group with arrow keys, in `pill` (Hover track, raised thumb) or `tabs` (2px ink underline) style. The indicator slides to the chosen option.
- **ToggleChip:** an on/off filter. A box that fills with ink and a bold check carries the state, not colour alone; the check pops in. Schedule's Classes and Deadlines filters use it.
- **Badge:** 28px tall at 14px, or 24px at 13px (`sm`, the size in rows), at 500, in neutral, accent, danger, warning or success on `-soft` tints, with an optional icon.
- **CourseTag:** the line bullet, a code such as RPL, IMK or KEW in Geist Mono semibold on the line's solid tone. It is 28px tall and fills the column up to the keyline; `sm` is 22px. A code is the initials of significant words (Indonesian and English stopwords dropped, numerals and roman numerals kept, at most four letters), or the first three letters of a one-word name.

### Lists
- **Rows** (`.rows`, `.row`): the one list of the app. A raised frame with a hairline and a 16px radius, hairlines between, and rows of `.row-lead`, `.row-main` (with `.row-title` and `.row-sub`) and `.row-end`. A whole row is one link or button. An arrow (`.chev`) says where a press leads, and a `.caret` turns over when a row opens in place.
- **Bands and strips:** a long list in groups keeps one frame, and each group opens with a sunken `.band` that names it and counts it. A `.strip` is a quiet line across a frame: a key, a sum or the way to the rest.
- **Flat** (`.rows.flat`): the same list straight on the page. Its text lines up with the heading over it, and a lit row reaches a little past both. Today uses it for its boards and its side column.
- **Facts** (`.facts`): a run of short facts with a dot between; a wrapped line never starts or ends on a dot. `.fact-course` is a course's tag and name read as one fact.
- **Struck** (`.struck`): work that is handed in is struck through, like a line ticked off a list.
- **Plate** (`.plate`): a room, set like the plate beside its door.
- **RowSkeletons:** a list on its way, in rows of the real size, so nothing jumps when it arrives.
- **Long lists:** Latest materials draws its rows 40 at a time as the end comes near, so a phone shows the first ones at once. Going back to it brings back as many as were drawn.

### Cards / Containers
- **Panel** (`.panel`): the frame of a list around a figure or a chart, padded by the inset, no shadow. Figures side by side are cells of one panel with hairlines between, not a card each.
- **Cards** (`.cards`): courses side by side on Materials ([CourseCard.svelte](src/lib/workspace/materials/CourseCard.svelte)), each at least 20rem wide. A card is the same frame, with the course's name in serif over what was posted last; cards beside each other share the line between.
- **Notice:** an inline status line with a 10px radius, a `-soft` tint with a 22% tone border, a fill-weight icon and one recovery action (Reconnect or Try again).
- **EmptyState:** a duotone icon (44px, or 32px compact), a title, one sentence of why, and one action.

**The One Frame Rule.** A list and a figure stand in the same frame, and a frame never holds another. What a frame parts, it parts with a hairline, a band or a strip.

### Inputs / Fields
- **SearchField:** as tall as a button beside it, Control Edge border, 8px radius and a 20px magnifier, with an optional key hint that phones and touch screens leave out. Escape clears it.
- **Focus:** fields turn the border `ring` with a 3px glow. Everything else gets a 2px `ring` outline at a 2px offset on `:focus-visible`, or 3px inside the edge for a row.

### Navigation
- **Places** ([workspace.svelte.ts](src/lib/workspace/workspace.svelte.ts)): Today `/dashboard`, Schedule `/schedule` (Timeline, Week, Day, Month, Agenda), Assignments `/assignments`, Materials `/materials`, Presensi `/presensi` and Record `/record`. Announcements, exams, the latest materials, the transcript and SKEM have pages one press inside.
- **Sidebar** ([Sidebar.svelte](src/lib/workspace/shell/Sidebar.svelte)): brand, search (Ctrl/⌘K), the six places, then sync status and account. Items are 44px with 24px icons, in muted Control type; the current place gets a sliding Selected marker and a fill icon in ink. Assignments shows how many are still to do in seven days, and the rail shows tooltips with keys.
- **Tab bar (phones):** the six places, 24px icons over 11px labels; the current one is fill and ink, with a short ink mark on the bar's edge.
- **Page header:** the name in the display serif with one line of facts, the actions for the whole page at the end, and under it a toolbar that stays. A page inside another leads with the way back, and Escape goes back too.
- **Shortcuts** (the workspace layout, `src/routes/(app)/+layout.svelte`): Ctrl/⌘K opens the command menu; G then T, S, A, M, P or R goes to a place; `[` toggles the sidebar; `?` lists shortcuts. Schedule adds T (today), J/K (previous and next) and L/W/D/M/A (views); Assignments and Materials add `/` to focus the filter.
- **Command menu** ([CommandMenu.svelte](src/lib/workspace/shell/CommandMenu.svelte)): 44rem wide near the top of the window, and the whole screen on a phone. With nothing typed it is a map of every page and action; typing finds courses, classes, deadlines and materials.
- **Event details** ([EventSheet.svelte](src/lib/workspace/shell/EventSheet.svelte)) open in a 30rem side sheet ([Sheet.svelte](src/lib/components/ui/Sheet.svelte)), which becomes a bottom sheet below 48rem.

### Departures Board
The lead over the board names the one item in view, with the time left at the end of its line. A title that needs the whole width has the time left above it, as on a phone.

[Departures.svelte](src/lib/workspace/today/Departures.svelte) sets a day as rows from [BoardRow.svelte](src/lib/workspace/today/BoardRow.svelte): time with the end time beneath, course tag, name, room plate and status. On Today it stands flat on the page with names over its columns, and in the agenda it sits in the frame of the list. The next row gets the `accent-soft` tint, a Next chip and the time left in `accent-ink`. The now row gets the same tint, an On now chip with a dot that pulses twice, and a 3px accent bar along its bottom edge for how much is behind. Done rows step back to muted ink, not opacity, so they stay readable. Deadlines carry a fill flag where a class says when it ends. Folded, the status and the room move under the name.

### Day Ribbon and Time Grids
- [DayRibbon.svelte](src/lib/workspace/today/DayRibbon.svelte): a 48px sunken track with hour ticks, in the lead panel of Today. Classes are course-tone segments at their real start and length, labelled by code in mono. Deadlines are round flags on stems, past time is hatched, and a 2px accent now cursor carries the time.
- [Timeline.svelte](src/lib/workspace/schedule/Timeline.svelte): one row per day with hours across, bars in lanes, deadlines as round flags with their time and name, today's row tinted, and an accent now line with a dot.
- [WeekGrid.svelte](src/lib/workspace/schedule/WeekGrid.svelte) (Week and Day): hours down, deadlines under the dates, blocks in lanes, and today's date in an accent circle. A week's blocks are course-tone ([ClassBlock.svelte](src/lib/workspace/schedule/ClassBlock.svelte)); a single day's are neutral boxes with a tag, and accent-tinted when on or next ([DayClass.svelte](src/lib/workspace/schedule/DayClass.svelte)).
- [MonthGrid.svelte](src/lib/workspace/schedule/MonthGrid.svelte): short course-tone lines in each day; on a phone, dots.
- The now line passes behind the words of a block (`--behind-text-blend`), so it never strikes a name through.

### Meeting Marks
[MeetingMarks.svelte](src/lib/workspace/presensi/MeetingMarks.svelte) draws a course's semester with one upright mark per meeting: filled in the course's colour once attended, grey when excused or sick, a red outline when missed, a grey outline when nobody recorded it, and faint while still to come. The list on Presensi shows them small and leaves them out when it folds; a course's page shows them as numbered cards. The words beside them always say the same.

### Icons
Phosphor only, through `<Icon>` ([Icon.svelte](src/lib/components/ui/Icon.svelte)), with names and weights registered in [phosphor-icons.mjs](scripts/phosphor-icons.mjs) and geometry inlined at build time from Phosphor's official core package. Use regular by default, fill for the current place, flags and status, duotone for empty states, and bold only for the check mark, the loading notch and the arrow of the course dropdown. Sizes: 20px by default, 16–18px beside small text, 24px in navigation, 24–26px in front of a row's name, and 32–44px for empty states.

### Motion
The grammar lives in the "Motion grammar" section of [app.css](src/lib/styles/app.css); overlay keyframes are applied in [overlays.css](src/lib/styles/overlays.css). It is short, so a glance never waits.

- **Reduced motion by distance.** Every distance is multiplied by `--move`, which is 1 by default and 0 under `prefers-reduced-motion`. Movement disappears; fades and colour feedback remain. Transitions then keep only colour, background-color, border-color, opacity, box-shadow and outline-color, the skeleton and pulses stop, and entrances lose their delays.
- **Time drawn to scale (the focal moment).** A class block reveals from its start edge to its real length with a clip-path inset, at full opacity so its label is never squashed. Horizontal (`.grow-x`) and vertical blocks (`.grow-y`) take 240ms, each delayed min(i, 6) × 16ms. Deadlines land with them (`.drop-in`, 160ms, delayed 40ms + min(i, 6) × 16ms). Now cursors land in place with a fade and a 6px drop (`.cursor-in`, 240ms after 60ms).
- **Lists** (`.enter`): rows rise 6px over 160ms, staggered `--stagger` (14ms) × min(i, 5).
- **Live:** the dot of the On now chip (`.pulse`) and the now dots of the calendar pulse twice over 1.6s, then hold still.
- **Schedule periods** slide in from 0.4 opacity and 20px in the direction of travel over 300ms. Stepping periods does not regrow blocks; switching views does.
- **Figures** ([CountUp.svelte](src/lib/components/ui/CountUp.svelte)) stand at their value straight away and roll over 700ms only when a refresh changes them; under reduced motion they change at once, and assistive technology reads only the final value.
- **The IPS line** draws with stroke-dashoffset over 360ms, each semester's point lands as the line reaches it, and the wash under it and the IPK reference fade in after.
- **Routes** fly in 6px over 220ms.
- **Overlays** pop in (tooltips, menus, dialogs), and sheets slide in from their edge (the right, or the bottom on phones); under reduced motion both are a fade.
- **Hover and state** keep the duration scale: 100ms (hover, colour and press), 160ms (overlay entry, the segmented indicator, carets) and 240ms (sidebar marker and width, sheet entry) on `--ease-out`; `--ease-in-out` handles sheet exit and the skeleton sweep. Live measures (meter fill, elapsed bar) glide over 600ms.

## Do's and Don'ts

### Do:
- **Do** give every course mark (tag, bar, block, flag, meeting mark) its line through `.course-tone` and `lineStyle(name)`, and call `registerCourses` with the courses on screen.
- **Do** use tokens through CSS variables in the component's own style, add each new colour pair to `check-design-tokens.mjs`, and keep `bun run check:design` passing.
- **Do** build a list from `.rows` and `.row` and a figure from `.panel`, and place what is in them on `--inset` and `--keyline`.
- **Do** give a course, or anything with more than a peek of detail, a page of its own.
- **Do** put `.tap` on a control that is drawn under 48px, and put its hover style behind `@media (hover: hover)`.
- **Do** set every time and figure in tabular numerals and every room in a mono plate.
- **Do** register an icon name and weight in `phosphor-icons.mjs` before using it.
- **Do** draw one value per semester as straight segments with a point per semester, never a smoothed curve; mark a reference such as the IPK with a dashed line that is named, and label only the latest, best and lowest values.
- **Do** pair every colour state with text or a glyph (the Next chip, the check box, the words beside the meeting marks) so it survives forced colours.
- **Do** label sample data as sample, call an elapsed deadline "Passed", and say when data is stale along with how to recover.
- **Do** multiply every motion distance by `--move`, so reduced motion keeps the fade and drops the movement.
- **Do** mix colours in oklab, and clip a box both ways or with a `clip-path`. Safari 16, the oldest the app runs on, turns a mix with transparent in oklch another hue and shows nothing inside a box clipped one way; `check:design` refuses both.

### Don't:
- **Don't** use the accent blue for decoration, categories, navigation or primary buttons.
- **Don't** tint a large box in a course colour, and don't use a colourful gradient or gradient text.
- **Don't** give a course a hue in the accent's blue range (240–275) or the warm range 20–70.
- **Don't** colour a course with a status colour or a status with a course hue.
- **Don't** put a list beside a panel with the details of its rows, or a card inside a card.
- **Don't** put a shadow on a resting frame, board or grid; use a hairline or a tone.
- **Don't** set a small label over a heading, or a bar down one side of a box; the heading and the frame already say it.
- **Don't** add utility classes, type sizes, radii or durations outside the scales, or type that scales with the viewport.
- **Don't** stretch a button wider than its words on a page.
- **Don't** use icons from another set, an icon font or emoji.
- **Don't** write "Overdue". Show "Not submitted" or "Submitted" only when Classroom reported the assignment's status; when it did not, show no status rather than a guess.
