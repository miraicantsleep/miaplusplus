#!/usr/bin/env python3
"""Finish a draft release built by .github/workflows/release.yml.

The platform jobs build in parallel and only upload their installers and
update signatures. This runs once they are done and writes, from what the
release holds:

- latest.json, the updater manifest, with public download links (a draft's
  API links are rejected by the app; the public ones work once published);
- the release notes, with install steps for each platform present.

Working from the release's assets rather than from this run means a rerun of
one platform (say, macOS) keeps the others that an earlier run uploaded, and
that a release can be finished without a platform whose build failed.

Env: TAG (v0.1.0-alpha.8), REPO (owner/name), RELEASE_ID, GH_TOKEN, and
DRY_RUN to write the files without uploading them.
"""

import datetime
import json
import os
import subprocess
import urllib.parse

TAG = os.environ["TAG"]
REPO = os.environ["REPO"]
RELEASE_ID = os.environ["RELEASE_ID"]
VERSION = TAG.removeprefix("v")

MACOS_IMAGE = f"MIA++_{VERSION}_universal.dmg"
MACOS_APP = f"MIA++_{VERSION}_universal.app.tar.gz"

# Each update bundle and the updater keys that point at it. An installed copy
# reads its installer-specific key first (windows-x86_64-nsis,
# linux-x86_64-appimage, darwin-{arch}-app) and falls back to the plain one,
# which always carries the same entry, signature included, so a link is never
# paired with another bundle's signature. A deb copy never updates itself,
# but its entry stays truthful. The universal macOS build serves both Apple
# Silicon (aarch64) and Intel (x86_64). The Android APK is universal too
# (arm64, 32-bit arm and x86_64); src-tauri/src/android_update.rs reads the
# key for the phone's architecture and installs the APK itself.
BUNDLES = [
    (f"MIA++_{VERSION}_x64-setup.exe", ["windows-x86_64-nsis", "windows-x86_64"]),
    (f"MIA++_{VERSION}_amd64.AppImage", ["linux-x86_64-appimage", "linux-x86_64"]),
    (f"MIA++_{VERSION}_amd64.deb", ["linux-x86_64-deb"]),
    (
        MACOS_APP,
        [
            "darwin-aarch64-app",
            "darwin-aarch64",
            "darwin-x86_64-app",
            "darwin-x86_64",
            "darwin-universal-app",
            "darwin-universal",
        ],
    ),
    (f"MIA++_{VERSION}_android.apk", ["android-aarch64", "android-armv7", "android-x86_64"]),
]

INTRO = """\
**Early alpha.** MIA++ is in very early development. Expect missing features, rough edges and breakage whenever ITS changes its pages.

MIA++ is an independent student project. It is **not** an official ITS product."""

WINDOWS = """\
### Install (Windows)
1. Download `MIA++_*_x64-setup.exe` below and run it. It installs for your user only, without admin rights.
2. The installer is not code-signed yet, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.
3. Sign in with your myITS account.
4. After that, MIA++ updates itself: new versions download in the background and install the next time you quit the app. Closing the window only hides it in the tray; to quit, right-click the MIA++ icon there."""

PORTABLE = """\
### Portable (no install)
Download `MIA++_*_x64-portable.zip`, extract it anywhere and run `MIA++.exe`. It needs the Microsoft Edge WebView2 Runtime, which Windows 10 and 11 normally include; if the window stays blank, install the runtime from Microsoft or use the installer above. The portable copy does not update itself: download the new zip when a release appears, and quit the old copy (right-click the MIA++ icon in the tray) before you run the new one. Your session and settings are still kept in your Windows profile, not next to the exe."""

LINUX = """\
### Install (Linux)
1. Download `MIA++_*_amd64.AppImage`, make it executable (`chmod +x`) and run it. It updates itself, like the Windows installer.
2. The AppImage needs FUSE 2. On Ubuntu, install `libfuse2` (`libfuse2t64` on 24.04 and later). Without it, run the file with `--appimage-extract-and-run`.
3. On Ubuntu and Debian, `MIA++_*_amd64.deb` installs it into the menu instead. The deb does not update itself: download the new one when a release appears.
4. Linux runs on WebKitGTK 4.1, which current Ubuntu, Fedora and Arch releases ship."""

MACOS = """\
### Install (macOS)
1. Download `MIA++_*_universal.dmg` below, open it and drag **MIA++** into **Applications**. It runs natively on both Apple Silicon and Intel Macs, with macOS 13.3 or later.
2. The app is not notarized with an Apple Developer certificate yet, so the first time macOS says it cannot be verified. Close that message, open **System Settings › Privacy & Security**, scroll down, and click **Open Anyway** next to MIA++. If macOS says it is damaged instead, run `xattr -cr /Applications/MIA++.app` in Terminal, then open it again. Run MIA++ from Applications, not from the disk image, so it can update itself.
3. Sign in with your myITS account.
4. After that, MIA++ updates itself: new versions download in the background and install the next time you quit the app (Cmd+Q)."""

ANDROID = """\
### Install (Android)
1. On your phone, download `MIA++_*_android.apk` below and open it. Android asks to allow installing apps from your browser or Files app the first time; allow it, then tap **Install**. It needs Android 8.0 or later.
2. Sign in with your myITS account.
3. After that, MIA++ updates itself: new versions download in the background. For the first update, tap **Update now** and turn on **Allow from this source** for MIA++ when Android asks. On Android 12 and later, later updates install by themselves when you leave the app."""

DATA = """\
### Your data
MIA++ signs in through the official myITS SSO window and keeps only the session cookie, in your system's credential store: Windows Credential Manager, the macOS keychain, the Secret Service on Linux, or storage encrypted with an Android Keystore key. What it loaded last stays on your device in an encrypted file for up to 7 days, so the app opens at once. Logging out removes both.

Checking in sends your location to MIA, which checks that you are in range of the class. On Linux the app finds that location by sending the addresses of nearby Wi-Fi access points to [beaconDB](https://beacondb.net). The app also contacts GitHub to look for updates."""


CHANGELOG_MARKERS = ("## What's Changed", "## New Contributors", "**Full Changelog**")


def gh(*args: str) -> str:
    done = subprocess.run(["gh", *args], capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        # gh's own message was captured along with its output, so pass it on.
        raise SystemExit(f"::error::gh {' '.join(args)} failed: {done.stderr.strip()}")
    return done.stdout


def link(name: str) -> str:
    return f"https://github.com/{REPO}/releases/download/{TAG}/{urllib.parse.quote(name)}"


def missing_files(names) -> list[str]:
    """Update files that the release's other files call for but it does not hold.

    A platform can be left out whole. An installer without its update bundle or
    signature, though, would only drop out of latest.json, and its installed
    copies would stay on the old version with no error anywhere.
    """
    needed = {f"{bundle}.sig" for bundle, _ in BUNDLES if bundle in names}
    # People install from the disk image, but the updater installs the archive.
    if MACOS_IMAGE in names:
        needed |= {MACOS_APP, f"{MACOS_APP}.sig"}
    return sorted(needed.difference(names))


def main() -> None:
    assets = {
        asset["name"]: asset
        for asset in json.loads(
            gh("api", f"repos/{REPO}/releases/{RELEASE_ID}/assets?per_page=100")
        )
    }

    missing = missing_files(assets)
    if missing:
        raise SystemExit(
            f"::error::The release lacks {', '.join(missing)}. Build that platform "
            "again, or delete its files from the draft to release without it."
        )

    platforms = {}
    for bundle, keys in BUNDLES:
        if bundle not in assets:
            continue
        signature = assets[f"{bundle}.sig"]
        entry = {
            "signature": gh(
                "api",
                "-H",
                "Accept: application/octet-stream",
                f"repos/{REPO}/releases/assets/{signature['id']}",
            ).strip(),
            "url": link(bundle),
        }
        for key in keys:
            platforms[key] = dict(entry)
    if not platforms:
        raise SystemExit("The release holds no signed update bundle.")

    sections = [INTRO]
    if f"MIA++_{VERSION}_x64-setup.exe" in assets:
        sections.append(WINDOWS)
    if f"MIA++_{VERSION}_x64-portable.zip" in assets:
        sections.append(PORTABLE)
    if any(name.startswith(f"MIA++_{VERSION}_amd64.") for name in assets):
        sections.append(LINUX)
    if MACOS_IMAGE in assets:
        sections.append(MACOS)
    if f"MIA++_{VERSION}_android.apk" in assets:
        sections.append(ANDROID)
    sections.append(DATA)
    notes = "\n\n".join(sections)

    manifest = {
        "version": VERSION,
        "notes": notes,
        "pub_date": datetime.datetime.now(datetime.timezone.utc)
        .isoformat(timespec="milliseconds")
        .replace("+00:00", "Z"),
        "platforms": platforms,
    }
    with open("latest.json", "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2, ensure_ascii=False)
    # Keep a changelog GitHub already generated on the release (its "Generate
    # release notes" button), so a rerun does not drop it.
    body = notes
    current = json.loads(gh("api", f"repos/{REPO}/releases/{RELEASE_ID}"))["body"] or ""
    current = current.replace("\r\n", "\n")
    starts = [i for i in (current.find(m) for m in CHANGELOG_MARKERS) if i >= 0]
    if starts:
        body += "\n\n" + current[min(starts) :].strip()
    with open("notes.md", "w", encoding="utf-8") as f:
        f.write(body)

    if os.environ.get("DRY_RUN"):
        print("Dry run: latest.json and notes.md written here, not uploaded.")
    else:
        gh("release", "upload", TAG, "latest.json", "--clobber", "--repo", REPO)
        # GitHub drops a draft's tag when an update leaves it out. It would have
        # to be picked again to publish, and a later run, which looks for the
        # draft by its tag, would start a second one.
        fields = ["-f", f"tag_name={TAG}", "-F", "body=@notes.md"]
        gh("api", "-X", "PATCH", f"repos/{REPO}/releases/{RELEASE_ID}", *fields)
    print(f"latest.json covers: {', '.join(sorted(platforms))}")


if __name__ == "__main__":
    main()
