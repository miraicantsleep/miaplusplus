# MIA++

One app for an ITS student's day. MIA++ puts your class timetable, Classroom deadlines and materials, attendance and grades in one place, behind one myITS sign-in. It runs on Windows, macOS, Linux and Android, in English and Indonesian.

> [!IMPORTANT]
> MIA++ is an independent student project, **not** an official ITS product. It is an early alpha, and it reads pages that ITS can change at any time, so parts of it can stop working without notice.

![Today in MIA++: the class that is on, the day drawn to scale and its schedule, beside this week's deadlines, attendance and announcements](docs/screenshots/today.png)

## What it does

- **Today** shows the next class or deadline and how long is left, the schedule of today and tomorrow, and beside it what is due this week, courses short on attendance and new announcements.
- **Schedule** shows classes and deadlines as a timeline, week, day, month or agenda, with UTS and UAS dates on a page of their own.
- **Assignments** lists every Classroom deadline with its submission status. You can search it and filter it.
- **Materials** gives each course a page with what its lecturers posted. Files save to Downloads, and Classroom pages open in the app.
- **Presensi** checks you in with the class code and tells you how many absences you have left in each course.
- **Record** holds your IPK, IPS by semester, transcript and SKEM progress.

It can also remind you before a class or a deadline. On a computer it waits in the tray for that, and can start by itself. On Android it looks for new deadlines and materials in the background a few times a day, and it can put your classes, exams and deadlines in the phone's own calendar.

## Install

Download the file for your system from the [latest release](https://github.com/miraicantsleep/miaplusplus/releases/latest).

| System | File | Good to know |
| --- | --- | --- |
| Windows 10, 11 | `MIA++_*_x64-setup.exe` | Installs for your user, without admin rights. There is also a portable `.zip`. |
| macOS 13.3 or later | `MIA++_*_universal.dmg` | Runs on Apple Silicon and Intel. |
| Linux | `MIA++_*_amd64.AppImage` or `.deb` | Needs WebKitGTK 4.1 and a keyring, such as GNOME Keyring or KWallet. The AppImage also needs FUSE 2. |
| Android 8 or later | `MIA++_*_android.apk` | Allow installing from your browser when Android asks. |

The builds do not carry a paid Windows or Apple certificate, so both systems warn you the first time. Each release explains how to get past that, step by step.

After that the app updates itself, except for the `.deb` and the portable `.zip`. Every update is signed, and the app refuses one whose signature does not match.

## Your account and your data

- You sign in on the official myITS page. MIA++ does not read or keep your password.
- The myITS session is kept in your system's credential store: Windows Credential Manager, the macOS keychain, the Secret Service on Linux, or storage encrypted with a key from the Android Keystore.
- What was loaded last is kept on your device in an encrypted file, for up to 7 days. The app opens with it at once, and shows it when ITS cannot be reached.
- The app talks to ITS (myITS, MIA, Classroom, Kemahasiswaan), to the Microsoft sign-in that myITS uses, and to GitHub for updates. It has no server of its own, no analytics and no ads.
- Checking in sends your location to MIA, which checks that you are in range of the class. On Linux the app finds that location by sending the addresses of nearby Wi-Fi access points to [beaconDB](https://beacondb.net).
- Logging out removes the session and the saved data.

## Build it yourself

You need [Bun](https://bun.sh) 1.3, [Rust](https://rustup.rs) 1.99 or later, and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
bun install
bun run dev          # the interface in a browser, on sample data
bun run tauri dev    # the app itself
bun run check:all    # types, tests, contrast, lint, format, Rust and a build
```

`bun run dev` needs no account: it fills every page with sample data. Add `?live` to `/dashboard` to pretend that a class is running.

For Android you also need the Android SDK and NDK. `bun run android:dev` starts the app on a phone or an emulator.

### Where things are

| Path | What it holds |
| --- | --- |
| `src/routes/(app)` | The pages |
| `src/lib/workspace` | What the pages share: the store, and the rules for schedules, deadlines, materials, attendance and grades |
| `src/lib/components`, `src/lib/styles` | The design system. Open `/design-system` in the preview to see it. |
| `src/lib/i18n/messages.ts` | Every text, English to Indonesian |
| `src-tauri/src/auth` | Sign-in, and reading MIA, Classroom and Kemahasiswaan |
| `src-tauri/gen/android` | The Android app: check-in notifications, reminders, the phone's calendar, the background check, updates |
| `PRODUCT.md`, `DESIGN.md` | What the app is for and how it should look |

### Release

1. Set the version in every file at once: `bun run version 0.1.0-alpha.9`. Merge that to `main`.
2. Tag the merged commit and push the tag: `git tag v0.1.0-alpha.9 && git push origin v0.1.0-alpha.9`.
3. GitHub Actions builds every platform into a draft release and writes its notes.
4. Try the files, then publish the draft. Installed copies find the update by themselves.

Put `[windows-only]`, `[linux-only]`, `[macos-only]` or `[android-only]` in the tag's message to build a single platform.

## Licence

MIA++ is open source under the [MIT licence](LICENSE). These parts keep their own terms:

- The Geist fonts: [SIL Open Font License 1.1](static/fonts/Geist-OFL.txt).
- The night photo on the sign-in page: [ITS Library](https://commons.wikimedia.org/wiki/File:ITS_Library.jpg) by Institut Teknologi Sepuluh Nopember, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
- The daytime photo on the sign-in page: from the [ITS website](https://www.its.ac.id/drpm/direktorat-riset-dan-pengabdian-kepada-masyarakat-2/its-research-center-building-4/). It belongs to ITS and is not under the MIT licence.
