# Android Port Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship MIA++ as a signed Android APK in the weekly Sunday release, with sign-in, check-in, reminders and material downloads working on a phone.

**Architecture:** Finish the existing `feat/android` branch (commit `305fb60` already stores the session in an Android Keystore-backed store, reads Android's host-less session cookie, schedules reminders with the OS, and adds safe areas and back-button handling). Generate the Tauri Android project, open the SSO sign-in in its own Android Activity (Tauri ≥ 2.11 mobile multi-window), take check-in location from `tauri-plugin-geolocation`, and add an `android` job to CI and to the parallel release workflow. Updates are a notice that links to the GitHub release; Android has no self-updater.

**Tech Stack:** Tauri 2.12.5 (Android), Rust targets `aarch64-linux-android` / `armv7-linux-androideabi` / `x86_64-linux-android`, Kotlin (generated project), SvelteKit + Svelte 5, Vitest, GitHub Actions (`ubuntu-22.04` has the Android SDK; NDK from `$ANDROID_NDK_LATEST_HOME`).

**Spec:** No separate spec. Decisions from the 2026-12-09 conversation are recorded under Global Constraints.

## As built (differences from the tasks below)

- **Updates:** Android updates itself instead of showing a notice (`src-tauri/src/android_update.rs`, `ApkInstallerPlugin.kt`). It reads the same release feed and `latest.json` as desktop and checks the APK against the Tauri update key. Android's `PackageInstaller` then installs it. The first time, "Update now" opens Android's "Install unknown apps" switch for MIA++, and the install continues when the user comes back with it on. On Android 12+, once MIA++ has installed itself, later updates install silently when the user leaves the app. Android does not let an app reopen itself after an update (background activity starts are blocked, even through the installer's result). So an update started with "Update now" posts a "MIA++ is updated, tap to open" notification from the new version instead.
- **Location:** no `tauri-plugin-geolocation`. The WebView's own geolocation is used, behind a native permission gate (`LocationPlugin.kt`, `location_allowed`). Asking natively first stops a refusal from looping the WebView prompt.
- **Sign-in Activity:** `activity_name` takes the bare class name (`"SignInActivity"`). tao adds the package. Closing the Tauri window does not finish the Activity, so `SignInPlugin.finish` does that.
- **versionCode:** `beta.N` maps to `500 + N`, so every beta sorts after every alpha of the same version (`0.2.0-beta.3` → `200503`). Alpha takes 0–499 and beta 500–998.
- **Downloads:** files are saved through MediaStore to the phone's Downloads (on Android 9 and older, the public Download folder) and opened from the toast.
- **Reminders:** scheduled through the notification plugin's `batch` command, because only batched notifications are saved and re-armed after a reboot. The plugin is pinned to upstream fix tauri-apps/plugins-workspace#3728 until a release after 2.8.1.
- **Capabilities:** `default.json` is used on every platform. `desktop.json` holds what is desktop-only, and `mobile.json` was removed.

## Global Constraints

- Work happens on `feat/android` (already exists on origin), merged up to `main` first. `main` gets it by PR.
- Distribution: signed APK attached to the GitHub release. No Play Store for now.
- Use only free and open-source components (official `tauri-plugin-*`, community plugins only under MIT/Apache).
- Do not weaken security: the `main-origin-guard` navigation rule, the SSO navigation allowlist (`allowed()`), the incognito/private sign-in, and `authorize()` on every command stay as they are on every platform.
- No mock data; no change to API contracts with ITS.
- App id stays `com.mirai.miaplusplus`; `minSdkVersion` stays Tauri's default `24` unless Task 3's spike forces a higher floor (record the reason in `tauri.conf.json`'s neighbouring comment in the plan PR).
- `versionCode = major*10_000_000 + minor*100_000 + patch*1_000 + pre`, where `pre` is the number after `alpha.` (`0.1.0-alpha.9` → `100009`), `500 +` the number after `beta.` (`0.2.0-beta.3` → `200503`), and `999` for a stable release (`0.2.0` → `200999`). Must strictly increase across every tag in release order.
- The release signing keystore is generated once and must be backed up by the owner outside GitHub. Losing it means every user has to uninstall to update.
- Desktop behaviour must not change. Every Android-only path is `#[cfg(target_os = "android")]` in Rust or behind `android` from `src/lib/platform.ts` in the frontend.

## Review Focus

1. **Back pressed or sign-in screen swiped away mid-login** → status returns to Signed out, no spinner stuck on "Signing in" (test in Task 3).
2. **Saved session unreadable after a reboot or lock-screen change** (Keystore key invalidated) → treated as signed out with the normal sign-in screen, never a crash or a raw error (test in Task 3).
3. **Location permission "Don't allow" or permanently denied** → check-in shows the Android "not allowed" message pointing at Settings › Apps › MIA++ › Permissions (test in Task 4).
4. **Notification permission refused on Android 13+** → reminders are not scheduled and the Notifications setting says they are blocked, instead of silently doing nothing (test in Task 7).
5. **Installing the next release's APK over the current one** → install succeeds (same key, higher `versionCode`) and the user stays signed in (checked in Task 8).

---

### Task 1: Bring `feat/android` up to date with `main`

**Files:**
- Modify (conflicts): `src/app.d.ts`, `src/lib/i18n/messages.ts`, `src/lib/workspace/notify/notifications.svelte.ts`, `src/lib/workspace/notify/notify.ts`, `src/lib/workspace/notify/notify.test.ts`, `src/lib/workspace/shell/AccountMenu.svelte`, `src/lib/workspace/workspace.svelte.ts`, `src/routes/login/+page.svelte`

**Interfaces:**
- Produces: a branch containing everything on `main` (macOS port, Classroom material polling, parallel releases) plus `305fb60`.

- [ ] **Step 1:** `git merge main` on `feat/android`.
- [ ] **Step 2:** Resolve the 8 conflicts keeping both sides: `main`'s 30-minute material polling (`materialPollInterval`, `newMaterialNotices`) and the branch's OS-scheduled reminders must both survive in `notify.ts`; on Android the material poll runs only while the app is open.
- [ ] **Step 3:** Run `bun run check:all`. Expected: all pass, including both sides' tests in `notify.test.ts`.
- [ ] **Step 4:** Commit the merge (`Merge branch 'main' into feat/android`).

### Task 2: Generate the Android project and boot it

**Files:**
- Create: `src-tauri/gen/android/**` (generated by `bun run tauri android init`)
- Modify: `src-tauri/gen/android/app/src/main/AndroidManifest.xml`, `src-tauri/.gitignore`, `src-tauri/capabilities/default.json`
- Create: `src-tauri/capabilities/mobile.json`

**Interfaces:**
- Produces: `bun run android:build` makes a debug APK; Tasks 3–8 build on this project.

- [ ] **Step 1:** Install the free Android command-line tools to `%LOCALAPPDATA%\Android\Sdk`, then `sdkmanager "platform-tools" "platforms;android-35" "build-tools;35.0.0" "ndk;27.2.12479018" "emulator" "system-images;android-35;google_apis;x86_64"`. Set `ANDROID_HOME` and `NDK_HOME` for the user.
- [ ] **Step 2:** `bun run tauri android init`. Commit `gen/android` except build outputs (keep its own `.gitignore`).
- [ ] **Step 3:** Manifest permissions: `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION`, `POST_NOTIFICATIONS`, `SCHEDULE_EXACT_ALARM`, `RECEIVE_BOOT_COMPLETED` (reminders survive reboot). `INTERNET` is already there.
- [ ] **Step 4:** Move desktop-only permissions out of `default.json` into a capability with `"platforms": ["linux","macOS","windows"]`; `mobile.json` has `"platforms": ["android"]` with `core:default` and `notification:default`.
- [ ] **Step 5:** `bun run tauri android build --debug --apk --target x86_64`, install it on the emulator (`adb install -r`), launch. Expected: the login screen renders at phone width with no console errors (`adb logcat -s Tauri/Console`).
- [ ] **Step 6:** Commit (`build(android): generate the Android project`).

### Task 3: Sign-in in its own Activity

**Files:**
- Create: `src-tauri/gen/android/app/src/main/java/com/mirai/miaplusplus/SignInActivity.kt` (empty subclass of `TauriActivity`)
- Modify: `src-tauri/gen/android/app/src/main/AndroidManifest.xml` (declare `SignInActivity`, `exported="false"`)
- Modify: `src-tauri/src/auth/mod.rs` (`run()`: the `WebviewWindowBuilder` chain)
- Modify: `src-tauri/src/auth/storage.rs` (unreadable store → no session)
- Test: `src-tauri/src/auth/mod.rs` tests, `src-tauri/src/auth/storage.rs` tests

**Interfaces:**
- Consumes: `session_from(cookies, hostless: bool)` and the Android `entry()` from `305fb60`.
- Produces: no new command; `auth_start_login` works on Android.

- [ ] **Step 1 (spike):** In `run()`, under `#[cfg(target_os = "android")]`, add `.activity_name("com.mirai.miaplusplus.SignInActivity")` to the builder. Build for the emulator and tap Sign in. Pass if the SSO page opens full-screen and `on_navigation` still blocks a non-allowlisted URL (try `https://example.com` from the address the SSO page links to). If the window cannot be created on API 24–31, raise `minSdkVersion` to the lowest level where it works and note it.
- [ ] **Step 2: Write the failing test** `storage::tests::unreadable_store_reads_as_no_session`: with an `entry()` that returns `Err(STORE_ERROR)` from `get_secret`, `load()` returns `Ok(None)`, not `Err`. (Review Focus 2.)
- [ ] **Step 3:** Run `cargo test --lib storage`. Expected: FAIL.
- [ ] **Step 4:** In `storage.rs`, on Android map a Keystore decryption failure (`keyring::Error::BadEncoding`/`PlatformFailure` from `get_secret`) to `Ok(None)` and delete the entry, so the user simply signs in again.
- [ ] **Step 5:** Run `cargo test --lib`. Expected: PASS.
- [ ] **Step 6 (device):** Sign in with a real ITS account on the emulator (owner does this step). Expected: the dashboard loads; kill the app (`adb shell am force-stop com.mirai.miaplusplus`), relaunch, still signed in.
- [ ] **Step 7 (device):** Start sign-in, press Back on the SSO screen. Expected: login screen shows "Signed out", button enabled again (the existing `WindowEvent::Destroyed` handler fires on Activity finish; if it does not, also handle `RunEvent::WindowEvent { event: Destroyed }` for the sign-in label). (Review Focus 1.)
- [ ] **Step 8:** `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings` and `bun run check:rust`. Commit (`feat(android): sign in through its own Activity`).

### Task 4: Check-in location from the Android location service

**Files:**
- Modify: `src-tauri/Cargo.toml` (`[target.'cfg(target_os = "android")'.dependencies] tauri-plugin-geolocation = "2"`), `src-tauri/src/lib.rs` (register under `#[cfg(target_os = "android")]`), `src-tauri/capabilities/mobile.json` (`geolocation:default`)
- Modify: `package.json` (`@tauri-apps/plugin-geolocation`)
- Modify: `src/lib/workspace/presensi/location.ts`, `src/lib/i18n/messages.ts`
- Test: `src/lib/workspace/presensi/location.test.ts`

**Interfaces:**
- Consumes: `currentPosition(geolocation, wifi)` and `systemDenied` from `location.ts`.
- Produces: `systemLookup` is true on Android; `fromSystem` on Android is `fromAndroid(): Promise<Fix>`, which rejects with `systemDenied` when permission is refused.

- [ ] **Step 1: Write the failing tests** in `location.test.ts`:
  - `"locates through the Android location service"`: `fromAndroid` with a plugin stub returning `{coords:{latitude:-7.28,longitude:112.79,accuracy:12}}` resolves to `{latitude:-7.28, longitude:112.79, accuracy:12}`.
  - `"reports a refused Android permission as not allowed"`: stub `checkPermissions` → `{location:"denied"}`, `requestPermissions` → `{location:"denied"}`; `currentPosition(undefined, fromAndroid)` → `{ok:false, problem:"denied"}`. (Review Focus 3.)
- [ ] **Step 2:** Run `bunx vitest run src/lib/workspace/presensi`. Expected: FAIL (`fromAndroid` not exported).
- [ ] **Step 3:** Implement `export async function fromAndroid(plugin = geolocationPlugin): Promise<Fix>`: `checkPermissions()`; if not `granted`, `requestPermissions(["location"])`; still not granted → `throw systemDenied`; else `getCurrentPosition({ enableHighAccuracy: true, timeout: 18_000, maximumAge: 0 })`. Add an Android branch to `locationMessages.denied`: "MIA++ is not allowed to use your location. Allow it in Settings › Apps › MIA++ › Permissions, and turn on Location." with its Indonesian entry.
- [ ] **Step 4:** Run the tests. Expected: PASS.
- [ ] **Step 5 (device):** On the emulator set a location (Extended controls › Location), open a class check-in. Expected: Android asks for location once; the check-in shows "Location shared with MIA".
- [ ] **Step 6:** Commit (`feat(android): check-in location from the Android location service`).

### Task 5: Material downloads land in Downloads

**Files:**
- Modify: `src-tauri/src/auth/mod.rs` (`classroom_download_material`)
- Modify (only if Step 1 fails): `src-tauri/Cargo.toml` (`tauri-plugin-android-fs`, MIT/Apache), `src-tauri/src/lib.rs`

**Interfaces:**
- Produces: `classroom_download_material` returns the same `material_io::DownloadedMaterial` on Android; the frontend's "Open" action uses the opener on the returned path.

- [ ] **Step 1 (spike):** On the emulator, download a Classroom material. Pass if the file appears in the Files app under Downloads and "Open" opens it.
- [ ] **Step 2 (only if Step 1 fails):** On Android, write the bytes through `tauri-plugin-android-fs`'s public-Downloads API instead of `download_dir()`, keeping the same file name rules (`suggested_name`, de-duplication) the desktop path uses.
- [ ] **Step 3:** Repeat Step 1. Expected: pass. Commit (`feat(android): save materials to Downloads`).

### Task 6: Hide desktop-only actions and add the update notice

**Files:**
- Modify: `src/lib/workspace/tray.svelte.ts`, `src/routes/+layout.svelte`, `src/lib/updates/updates.svelte.ts`, `src/lib/open-url.ts` (desktop-only `invoke`s skipped when `android`)
- Modify: `src-tauri/src/updates.rs` → move `newer_releases` and the feed fetch into `src-tauri/src/release_feed.rs` (no `cfg`), keep the desktop updater in `updates.rs`
- Create: command `android_update_check` in `src-tauri/src/release_feed.rs` under `#[cfg(target_os = "android")]`
- Test: `src-tauri/src/release_feed.rs` tests (moved from `updates.rs`), `src/lib/updates/updates.test.ts`

**Interfaces:**
- Produces: `android_update_check(window) -> Result<Option<String>, String>` returning the newest same-channel tag (e.g. `"v0.2.0"`), or `None`. The About dialog shows "Version X is available" with a button that opens `https://github.com/miraicantsleep/miaplusplus/releases/tag/<tag>` via the opener.

- [ ] **Step 1: Write the failing test** `"Android never calls the desktop updater or tray commands"`: with `android = true`, the updates store's `check()` invokes `android_update_check` and nothing named `desktop_*`.
- [ ] **Step 2:** Run it. Expected: FAIL.
- [ ] **Step 3:** Move the feed code (the existing `lists_newer_releases_on_the_current_channel_newest_first` test moves with it and must still pass), add the command, gate the frontend calls.
- [ ] **Step 4:** `bun run check:all`. Expected: PASS on desktop; `cargo clippy --target aarch64-linux-android` clean.
- [ ] **Step 5:** Commit (`feat(android): update notice and desktop-only actions hidden`).

### Task 7: Notification permission and reminders on a phone

**Files:**
- Modify: `src/lib/workspace/notify/notifications.svelte.ts`, the Notifications settings component it feeds, `src/lib/i18n/messages.ts`
- Test: `src/lib/workspace/notify/notify.test.ts`

**Interfaces:**
- Consumes: the OS-scheduled reminders from `305fb60` and `main`'s material polling (merged in Task 1).
- Produces: a `permission: "granted" | "denied" | "prompt"` state on the notifications store.

- [ ] **Step 1: Write the failing test** `"does not schedule reminders when Android refuses notifications"`: with `permissionGranted()` → `false` and `requestPermission()` → `"denied"`, the scheduler schedules nothing and the store's `permission` is `"denied"`. (Review Focus 4.)
- [ ] **Step 2:** Run it. Expected: FAIL. **Step 3:** Implement; the settings row shows "Notifications are blocked. Allow them in Settings › Apps › MIA++ › Notifications." (plus Indonesian). **Step 4:** PASS.
- [ ] **Step 5 (device):** Allow notifications, add a class starting in 31 minutes (or use the existing sample-data mode), force-stop the app. Expected: the 30-minute reminder arrives while the app is closed; after `adb reboot`, a later reminder still arrives.
- [ ] **Step 6:** Commit (`feat(android): ask for notification permission and say when it is blocked`).

### Task 8: Signed APK in CI and in the Sunday release

**Files:**
- Modify: `src-tauri/gen/android/app/build.gradle.kts` (release `signingConfig` from `keystore.properties`, written by CI)
- Create: `.github/scripts/android-version-code.py`
- Modify: `.github/workflows/check.yml` (job `android`), `.github/workflows/release.yml` (job `android`, target option `android`, `all` includes it), `.github/scripts/finalize-release.py` (Android install section when `MIA++_{version}_android.apk` is present)
- Test: `.github/scripts/test_android_version_code.py`

**Interfaces:**
- Produces: `android-version-code.py <tag>` prints the integer from Global Constraints; release asset `MIA++_{version}_android.apk` (universal, `aarch64` + `armv7`).

- [ ] **Step 1: Write the failing test** `test_android_version_code.py`: `v0.1.0-alpha.9` → `100009`; `v0.1.0` → `100999`; `v0.2.0-beta.3` → `200003`; `v0.2.0` → `200999`; `v1.0.0` → `10000999`; every pair in that order is strictly increasing; `v0.1.0-rc` (no number) exits non-zero.
- [ ] **Step 2:** `python3 -m unittest .github/scripts/test_android_version_code.py`. Expected: FAIL. **Step 3:** Implement. **Step 4:** PASS.
- [ ] **Step 5:** Generate the release keystore (`keytool -genkeypair -v -keystore mia.jks -alias miaplusplus -keyalg RSA -keysize 4096 -validity 10000`). Set secrets `ANDROID_KEYSTORE` (base64), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`. **Hand `mia.jks` and its passwords to the owner for an offline backup before deleting the local copy.**
- [ ] **Step 6:** `check.yml` job `android` (ubuntu-22.04, rust-cache `checks-android`, `save-if` main): `rustup target add aarch64-linux-android`, `bun run tauri android build --debug --apk --target aarch64`. Release job `android` (needs `plan`, uploads to `needs.plan.outputs.release_id` with `gh release upload`): write `keystore.properties`, build `--apk --target aarch64 --target armv7` with `--config '{"bundle":{"android":{"versionCode":N}}}'`, rename to `MIA++_{version}_android.apk`. `finalize` needs `android` like the other platforms.
- [ ] **Step 7:** `actionlint` clean; push the branch; PR checks green including `android`.
- [ ] **Step 8:** Throwaway draft release `v0.1.0-alpha.9-ci.1` from the branch (as for the desktop CI test): APK present, signed (`apksigner verify --print-certs`), notes include the Android section. Install it on the emulator, then install a second build with the next `versionCode` over it. Expected: update installs, still signed in. (Review Focus 5.) Delete the test tag and draft.
- [ ] **Step 9:** Commit (`ci(android): build, sign and release the APK`), open the PR `feat/android` → `main`.
