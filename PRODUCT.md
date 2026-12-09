# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Desktop app built with Tauri 2: a SvelteKit SPA in a system webview. Releases ship a Windows installer, for Linux an AppImage and a deb, and for macOS a universal DMG. The same frontend also runs in a plain browser as a sample-data preview.)

## Users

Any ITS (Institut Teknologi Sepuluh Nopember, Surabaya) student, across departments. They open it two ways:

- Quick glances in the morning and between classes to see what's next, where it is, and what's due. Usually on a laptop at a desk or in a lecture hall.
- Evening sessions to plan the week and work through deadlines.

## Product Purpose

MIA++ puts a student's class timetable (MIA), Classroom (Moodle) assignment deadlines and academic progress (IPK, SKS, SKEM) on one screen, behind one myITS sign-in. Today those live in separate ITS apps. Success means a student no longer has to open MIA, Classroom and Kemahasiswaan separately to know their day and week.

## Positioning

It is an independent student project, not an official ITS product. It signs in once through myITS SSO and connects to MIA, Classroom and Kemahasiswaan on the student's behalf, so it can combine data that no single ITS app shows together.

## Operating Context

- Sign-in uses the official myITS SSO window (Microsoft-backed). The app keeps only the central session cookie, stored in the system credential store.
- Data comes from three services:
  - MIA: recurring and dated class slots with room codes and lecturers, IPK and earned/taken SKS, the transcript (each course's counted grade), and each class's meetings and planned meeting count. MIA offers students no exam schedule or announcements.
  - Classroom: deadlines for assignments, quizzes and other activities for the past 14 days and the next 6 weeks, each assignment's submission status (assignments without a due date count as due at the end of the week), and course announcements.
  - Kemahasiswaan: SKEM credits, IPK SKEM and completion status.
- Each service can be connecting, connected or failed independently, and failures must offer Reconnect or Try again.
- All times are Jakarta time (WIB).

## Capabilities and Constraints

- Strict CSP. Fonts, images and scripts are self-hosted, and every network call goes through the Rust backend.
- Terminology stays as ITS uses it: IPK, SKS, SKEM, MIA, Classroom, Kemahasiswaan, myITS.
- Interface language is English. Copy is written in complete sentences so it can be translated later.
- The non-Tauri browser build shows a sample dashboard and must not imply that it shows real data.

## Brand Commitments

- MIA++ pairs the myITS Academics mark with Geist `++` lettering. The app icon is in `src-tauri/icons/` and `static/favicon.png`. [Original Academics mark](https://portal.its.ac.id/images/icon-app/myITS-Academics.png)
- The app must never present itself as an official ITS product.

## Evidence on Hand

- Sample data is in `src/lib/workspace/data.ts` (`createSampleEvents`, `academicSample`). Mark it as sample wherever it appears.
- There are no testimonials, user counts or endorsements, and none may be invented.

## Product Principles

1. The day and week come first. What's next and what's due should be readable at a glance.
2. Be honest about data state. Always show whether data is loading, missing, stale or sample.
3. Respect the student's account. Collect as little as possible, use only the official sign-in, and make sign-out clear.
4. Use ITS's own words for ITS concepts.

## Accessibility & Inclusion

- WCAG 2.2 AA: 4.5:1 text contrast and 3:1 for boundaries, checked by `scripts/check-design-tokens.mjs`.
- Full keyboard use.
- Support reduced motion, high contrast and forced colours.
- Usable at 375px wide.
