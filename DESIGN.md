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
    fontSize: "2rem"
    fontWeight: 400
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  heading:
    fontFamily: "Geist Serif, ui-serif, Georgia, Times New Roman, serif"
    fontSize: "1.25rem"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "-0.01em"
  figure:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1.5rem"
    fontWeight: 600
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  lead:
    fontFamily: "Geist Serif, ui-serif, Georgia, Times New Roman, serif"
    fontSize: "1.5rem"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "-0.01em"
  title:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1rem"
    fontWeight: 600
    lineHeight: 1.25
    letterSpacing: "-0.011em"
  time:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "1rem"
    fontWeight: 600
    lineHeight: 1.1
    letterSpacing: "-0.01em"
    fontFeature: "tnum"
  body:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.5
  control:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 500
    lineHeight: 1
  meta:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 400
    lineHeight: 1.5
  axis:
    fontFamily: "Geist, ui-sans-serif, system-ui, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "0.6875rem"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: "tnum"
  plate:
    fontFamily: "Geist Mono, ui-monospace, SFMono-Regular, Consolas, Liberation Mono, monospace"
    fontSize: "0.75rem"
    fontWeight: 500
    lineHeight: 1.3
  code:
    fontFamily: "Geist Mono, ui-monospace, SFMono-Regular, Consolas, Liberation Mono, monospace"
    fontSize: "0.625rem"
    fontWeight: 600
    lineHeight: 1
rounded:
  2xs: "0.125rem"
  xs: "0.25rem"
  sm: "0.375rem"
  md: "0.5rem"
  lg: "0.75rem"
  pill: "999px"
spacing:
  "0-5": "0.125rem"
  "1": "0.25rem"
  "1-5": "0.375rem"
  "2": "0.5rem"
  "3": "0.75rem"
  "4": "1rem"
  "5": "1.25rem"
  "6": "1.5rem"
  "8": "2rem"
  "10": "2.5rem"
  "12": "3rem"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-on}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2rem"
    padding: "0 0.75rem"
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2rem"
    padding: "0 0.75rem"
  button-secondary-hover:
    backgroundColor: "{colors.hover}"
  button-ghost:
    textColor: "{colors.fg-muted}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2rem"
    padding: "0 0.75rem"
  button-ghost-hover:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.fg}"
  button-danger:
    backgroundColor: "{colors.danger}"
    textColor: "{colors.danger-on}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2rem"
    padding: "0 0.75rem"
  icon-button:
    textColor: "{colors.fg-muted}"
    rounded: "{rounded.sm}"
    size: "2rem"
  icon-button-hover:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.fg}"
  segmented-track:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.md}"
    padding: "0.1875rem"
  segmented-option-selected:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "1.625rem"
  toggle-chip:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg-muted}"
    rounded: "{rounded.sm}"
    height: "1.75rem"
    padding: "0 0.5rem 0 0.375rem"
  badge-neutral:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.fg-muted}"
    rounded: "{rounded.xs}"
    height: "1.25rem"
    padding: "0 0.4375rem"
  badge-accent:
    backgroundColor: "{colors.accent-soft}"
    textColor: "{colors.accent-ink}"
    rounded: "{rounded.xs}"
    height: "1.25rem"
    padding: "0 0.4375rem"
  search-field:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2rem"
    padding: "0 0.5rem"
  nav-item:
    textColor: "{colors.fg-muted}"
    typography: "{typography.control}"
    rounded: "{rounded.sm}"
    height: "2rem"
    padding: "0 0.5rem"
  nav-item-current:
    backgroundColor: "{colors.active}"
    textColor: "{colors.fg}"
  room-plate:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.fg}"
    typography: "{typography.plate}"
    rounded: "{rounded.xs}"
    padding: "0.125rem 0.375rem"
  departure-row:
    textColor: "{colors.fg}"
    height: "3.5rem"
    padding: "0.5rem 0.75rem"
  departure-row-next:
    backgroundColor: "{colors.accent-soft}"
  tooltip:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-on}"
    rounded: "{rounded.sm}"
    padding: "0.3125rem 0.5rem"
  panel:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.lg}"
    padding: "1rem"
  overlay:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.lg}"
---

# Design System: MIA++

<!-- impeccable:design-map -->
Name: MIA++
Colors: primary: primary oklch(0.225 0.008 265); secondary: accent oklch(0.55 0.16 258); tertiary: danger oklch(0.53 0.19 25); neutral: bg oklch(0.992 0.002 265) (+23 more in the sidecar)
Fonts: Geist Serif (display, heading, lead); Geist (figure, title, time, body, control, meta, axis); Geist Mono (plate)
Spacing: 0-5 0.125rem, 1 0.25rem, 1-5 0.375rem, 2 0.5rem, 3 0.75rem, 4 1rem, 5 1.25rem, 6 1.5rem, 8 2rem, 10 2.5rem, 12 3rem
Radius: xs 0.25rem, sm 0.375rem, md 0.5rem, lg 0.75rem
North Star: "The Day as a Departures Board"
Rules:
- The One Accent Rule. Blue means now, next, focus or selection.
- The Line Rule. A course keeps one hue and one code on every surface.
- The Ink Action Rule. The strongest action on a screen is ink, not colour.
- The Tabular Clock Rule. Every time, date, count and figure uses tabular numerals (`<time>` or `.num`), so columns of times line up like a board.
- The Plate Rule. Geist Mono appears only on room plates, course codes and keycaps.
- The Serif Title Rule. Geist Serif, at 400 only, names the page and the one item a view is about; figures, labels and controls stay in Geist.
- The Grounded Page Rule. Panels, boards and grids never cast a shadow at rest.
- The List Rhythm Rule. Lists space by the ink, on three steps from `tokens.css`: text sits `--list-row-space` (12px) from each hairline or tint edge, a group such as a day opens `--list-break` (24px) above its heading, and a section opens `--section-break` (48px) with its heading `--list-break` above its content. Headings are trimmed to their capitals and baseline (`text-box`); rows pad by the step less `--ink-air`, and by the full step under a room plate.
Elevation:
- Seat: --shadow-xs
- Popover: --shadow-popover
- Dialog: --shadow-dialog
Don't:
- Don't use the accent blue for decoration, categories, charts, navigation or primary buttons.
- Don't give a course a hue in the accent's blue range (240–275) or the warm range 20–70.
- Don't colour a course with a status colour or a status with a course hue.
- Don't put a shadow on a resting panel, board or grid; use a hairline or a tone.
- Don't add type sizes, radii or durations outside the scales and the motion grammar, or type that scales with the viewport.
- Don't use icons from another set, an icon font or emoji.
- Don't write "Overdue". Show "Not submitted" or "Submitted" only when Classroom reported the assignment's status; when it did not, show no status rather than a guess.
Do:
- Do give every course mark (tag, bar, block, flag, swatch) its line through `.course-tone` and `lineStyle(name)`, and call `registerCourses` with the courses on screen.
- (+6 more)
Map: src/lib/styles/tokens.css
Map: scripts/check-design-tokens.mjs
Map: src/routes/design-system/+page.svelte
Map: src/lib/components/course/courses.svelte.ts
Map: src/lib/workspace/shell/PageHeader.svelte
Map: src/lib/workspace/shell/MobileNav.svelte
Map: src/lib/styles/app.css
Map: src/lib/components/ui
Full: .impeccable/design-full.md (read a section when you need its detail)
