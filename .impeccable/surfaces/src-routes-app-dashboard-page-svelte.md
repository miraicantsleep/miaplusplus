---
version: 1
slug: "src-routes-app-dashboard-page-svelte"
primary_target: "src/routes/(app)/dashboard/+page.svelte"
related_targets: ["src/routes/login/+page.svelte","src/routes/(app)/schedule/+page.svelte","src/routes/(app)/assignments/+page.svelte","src/routes/(app)/materials/+page.svelte","src/routes/(app)/presensi/+page.svelte","src/routes/(app)/record/+page.svelte"]
---

# Workspace and sign-in

Scope: the signed-in workspace (`/dashboard` Today, `/schedule`, `/assignments`, `/materials`, `/presensi`, `/record` and the pages one press inside them, all Operate) and `/login` (Operate: one task, sign in). Audience and job: see PRODUCT.md. Tasks: know what's next, where, and what's due; check in to a class; plan the week; find and read materials; check attendance and progress. States: sample (browser), connecting, connected, failed per service, stale refresh, empty day, empty filter.

## Direction contract

THESIS: The day as a departures board. Today's classes and deadlines run as rows of time, course line, room plate and live status, with the next departure lit in the accent blue and the day drawn to scale above it. This refuses the category default of a greeting plus a grid of equal stat cards.

OWN-WORLD: Graphite neutrals (hue 265, near-zero chroma), sidebar one tone deeper than the content, ink-set primary buttons, one calm blue accent (hue 258) for now, next, focus and selection. Twelve muted course "line" hues give every course one colour and one short code (RPL, IMK) on every surface; the colour stays in the tag, the meeting marks and the small blocks of the calendar and the day ribbon, and never tints a large box. Geist for text, Geist Serif for page titles and the item in view, Geist Mono for room plates, codes and keys, tabular figures for times. Large type: 16px names, 30px page titles, 40px for the one figure a page is about. One frame for lists and figures, hairline borders, 6/8/10/16 radii, shadows only on overlays. Motion: classes grow from their start to their real length, lists rise in a short capped stagger, periods slide the way you travel; reduced motion keeps fades and drops movement.

STORY: Within a second the student sees what is on now or next, where, and what is due. They check in from the lead when a class opens it, open any item in a side sheet with its source link, switch to Schedule to plan (Timeline, Week, Day, Month, Agenda), work through Assignments, open a course's page in Materials or in Presensi and switch course from its heading, and read IPK, SKS and SKEM in Record. One page answers one question; no list stands beside a panel with the details of its rows.

FIRST VIEWPORT: Desktop has a collapsible graphite sidebar (Search ⌘K, six places, sync status, account). The page's name stands in the serif with the date and the lecture week. Today's main column holds the lead panel (current or next item with countdown, an open check-in, then the to-scale day ribbon with the now cursor), today's schedule as a board flat on the page, Tomorrow with a link to Schedule, and upcoming exams. A quieter side column, straight on the page with smaller tags and no lines between its rows, holds Due this week, Presensi and Announcements; where the two columns have less than 58rem it follows the main column. Today ends at tomorrow: the week belongs to Schedule and academic progress to Record. Phones get a slim top bar, the same column stacked with the countdown first in the lead, and a bottom bar with the six places. Login: sign-in column left, a credited ITS campus photo right, one per theme and pulled toward the graphite palette: the ITS Research Center Building in daylight for light mode, the ITS Library at night, its amber light cooled, for dark mode (CC BY-SA 4.0). Below 64rem the photo is a band under the sign-in column.

FORM: Transit departure board, candidate 4 of 7 on the grounded list, seed:cf00c75080998ff9.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
