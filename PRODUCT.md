# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(An app for computers and Android phones, built with Tauri 2: a SvelteKit SPA in the system webview. Releases ship a Windows installer, for Linux an AppImage and a deb, for macOS a universal DMG, and for Android an APK. The same frontend also runs in a plain browser as a sample-data preview.)

## Users

Any ITS (Institut Teknologi Sepuluh Nopember, Surabaya) student, across departments. They open it three ways:

- Quick glances in the morning and between classes to see what's next, where it is, and what's due. On a phone while walking, or on a laptop in a lecture hall.
- Checking in: when a class opens attendance, they have a few minutes to enter its code, on a phone, in class.
- Evening sessions to plan the week, work through deadlines and read materials.

## Product Purpose

MIA++ puts a student's class timetable and attendance (MIA), Classroom (Moodle) deadlines and materials, and academic progress (IPK, SKS, SKEM) in one app, behind one myITS sign-in. Today those live in separate ITS apps. Success means a student no longer has to open MIA, Classroom and Kemahasiswaan separately to know their day and week.

## Positioning

It is an independent student project, not an official ITS product. It signs in once through myITS SSO and connects to MIA, Classroom and Kemahasiswaan on the student's behalf, so it can combine data that no single ITS app shows together.

## Operating Context

- Sign-in uses the official myITS SSO window (Microsoft-backed). The app keeps the central session cookie in the system credential store, and what it loaded last in an encrypted file on the device for up to 7 days, so that it opens at once. Signing out removes both.
- Data comes from three services:
  - MIA: recurring and dated class slots with room codes and lecturers, IPK and earned/taken SKS, the transcript (each course's counted grade), each class's meetings, attendance and planned meeting count, and check-in with a class code. MIA offers students no exam schedule or announcements.
  - Classroom: deadlines for assignments, quizzes and other activities over the semester (the past 14 days and the next 6 weeks when Classroom does not say when it runs), each assignment's and quiz's submission status (assignments without a due date count as due at the end of the week), course announcements, and what lecturers posted in each course.
  - Kemahasiswaan: SKEM credits, IPK SKEM and completion status.
- Each service can be connecting, connected or failed independently, and failures must offer Reconnect or Try again.
- All times are Jakarta time (WIB).

## Capabilities and Constraints

- Strict CSP. Fonts, images and scripts are self-hosted, and every network call goes through the Rust backend.
- Terminology stays as ITS uses it: IPK, SKS, SKEM, MIA, Classroom, Kemahasiswaan, myITS.
- The interface is in English and casual Indonesian. English is the key, so every new text needs its Indonesian in `src/lib/i18n/messages.ts`.
- ITS has no API for this. The app reads the pages and requests the ITS sites use themselves, so it asks for as little as it can and must say so when a page changes and something cannot be read.
- The non-Tauri browser build shows a sample dashboard and must not imply that it shows real data.

## Brand Commitments

- MIA++ pairs the myITS Academics mark with Geist `++` lettering. The app icon is in `src-tauri/icons/` and `static/favicon.png`. [Original Academics mark](https://portal.its.ac.id/images/icon-app/myITS-Academics.png)
- The app must never present itself as an official ITS product.

## Evidence on Hand

- Sample data is in `src/lib/workspace/data.ts` (`createSampleEvents`, `academicSample`). Mark it as sample wherever it appears.
- There are no testimonials, user counts or endorsements, and none may be invented.

## Product Principles

1. The day and week come first. What's next and what's due should be readable at a glance.
2. One thing per page. Students found the first version crowded and small: a page answers one question in large type, and the details are a press away on a page of their own.
3. Be honest about data state. Always show whether data is loading, missing, stale or sample.
4. Respect the student's account. Collect as little as possible, use only the official sign-in, and make sign-out clear.
5. Use ITS's own words for ITS concepts.

## Accessibility & Inclusion

- WCAG 2.2 AA: 4.5:1 text contrast and 3:1 for boundaries, checked by `scripts/check-design-tokens.mjs`.
- Full keyboard use.
- Support reduced motion, high contrast and forced colours.
- Usable at 360px wide, with touch targets of 48px.
