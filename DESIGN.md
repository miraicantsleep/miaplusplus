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

<!-- impeccable:design-map -->
Name: MIA++
Colors: primary: primary oklch(0.225 0.008 265); secondary: accent oklch(0.55 0.16 258); tertiary: danger oklch(0.53 0.19 25); neutral: bg oklch(0.992 0.002 265) (+23 more in the sidecar)
Fonts: Geist Serif (display, heading, lead, card-name); Geist (standing, figure, title, time, body, name, control, second, meta, mark); Geist Mono (plate, code, keycap)
Spacing: 0-5 0.125rem, 1 0.25rem, 1-5 0.375rem, 2 0.5rem, 2-5 0.625rem, 3 0.75rem, 4 1rem, 5 1.25rem, 6 1.5rem, 8 2rem, 10 2.5rem, 12 3rem, 16 4rem
Radius: 2xs 0.125rem, xs 0.375rem, sm 0.5rem, md 0.625rem, lg 1rem, pill 999px
North Star: "The Day as a Departures Board"
Rules:
- The One Accent Rule. Blue means now, next, focus or selection. It never decorates, never marks a category or a place and never fills a primary button.
- The Line Rule. A course keeps one hue and one code on every surface. Hues are handed out in name order, so up to twelve courses on screen never collide; course hues never carry status, and status colours never mark a course.
- The Small Colour Rule. A course's colour stays in its tag, its meeting marks, its flags and the small blocks of the calendar and the day ribbon. A class that fills the width of a page, as in the Day view, is a neutral box with a tag, because a large tint shouts over the words in it.
- The Ink Action Rule. The strongest action on a screen is ink, not colour.
- The Attendance Colour Rule. One absence left or none is amber; only a course below the minimum is red, because only that one cannot be put right.
- The Tabular Clock Rule. Every time, date, count and figure uses tabular numerals (`<time>` or `.num`), so columns of times line up like a board.
- The Plate Rule. In the interface, Geist Mono appears only on plates, course codes and keycaps. Grade letters are set as plates, and code in a Classroom page keeps the mono.
- The Serif Title Rule. Geist Serif, at 400 only, names the page, the one item in view and the courses on Materials; figures, labels and controls stay in Geist.
- The Two Lines Rule. Everything in a frame starts on the inset or on the keyline, so times and tags run down one line and names down another. A page's groups are parted by `--section-gap`; a quieter column sets that token rather than a gap of its own.
- The Own Width Rule. A list folds by its own width, not by the screen's, so it reads the same in a side column as on a phone. The screen's width decides the shell, the margins and what a phone leaves out.
- The Grounded Page Rule. Frames, boards and grids never cast a shadow. Anything that does not float is separated by a hairline or a tone.
- The Slim Control Rule. Controls are drawn slim and pressed wide: the drawn size says how much a control matters, and `.tap` gives the finger its 48px.
- The No Stuck Hover Rule. A hover style on something that stays on screen after a press sits behind `@media (hover: hover)`, because a finger leaves the hover behind. The press itself uses `:active`.
- The One Frame Rule. A list and a figure stand in the same frame, and a frame never holds another. What a frame parts, it parts with a hairline, a band or a strip.
Elevation:
- Seat: --shadow-xs
- Popover: --shadow-popover
- Dialog: --shadow-dialog
Don't:
- Don't use the accent blue for decoration, categories, navigation or primary buttons.
- Don't tint a large box in a course colour, and don't use a colourful gradient or gradient text.
- Don't give a course a hue in the accent's blue range (240–275) or the warm range 20–70.
- Don't colour a course with a status colour or a status with a course hue.
- Don't put a list beside a panel with the details of its rows, or a card inside a card.
- Don't put a shadow on a resting frame, board or grid; use a hairline or a tone.
- Don't set a small label over a heading, or a bar down one side of a box; the heading and the frame already say it.
- Don't add utility classes, type sizes, radii or durations outside the scales, or type that scales with the viewport.
- Don't stretch a button wider than its words on a page.
- Don't use icons from another set, an icon font or emoji.
- Don't write "Overdue". Show "Not submitted" or "Submitted" only when Classroom reported the assignment's status; when it did not, show no status rather than a guess.
Do:
- Do give every course mark (tag, bar, block, flag, meeting mark) its line through `.course-tone` and `lineStyle(name)`, and call `registerCourses` with the courses on screen.
- Do use tokens through CSS variables in the component's own style, add each new colour pair to `check-design-tokens.mjs`, and keep `bun run check:design` passing.
- Do build a list from `.rows` and `.row` and a figure from `.panel`, and place what is in them on `--inset` and `--keyline`.
- Do give a course, or anything with more than a peek of detail, a page of its own.
- Do put `.tap` on a control that is drawn under 48px, and put its hover style behind `@media (hover: hover)`.
- (+7 more)
Map: src/lib/styles/tokens.css
Map: src/lib/styles/app.css
Map: src/lib/styles/overlays.css
Map: src/lib/styles/reset.css
Map: scripts/check-design-tokens.mjs
Map: scripts/phosphor-icons.mjs
Map: src/routes/design-system/+page.svelte
Map: src/lib/components/ui
Map: src/lib/components/course
Map: src/lib/workspace/shell/PageHeader.svelte
Map: src/lib/workspace/shell/MobileNav.svelte
Map: src/lib/workspace/today/BoardRow.svelte
Full: .impeccable/design-full.md (read a section when you need its detail)
