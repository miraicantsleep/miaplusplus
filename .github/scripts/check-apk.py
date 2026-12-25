#!/usr/bin/env python3
"""Check the release APK before it is signed for the updater and uploaded.

Two mistakes would build without an error and only show on phones:

- Signing with another keystore. Android only installs an update that has the
  installed copy's certificate, so nobody could update again.
- Shrinking. R8 removes and renames whatever no Kotlin code uses, and that
  includes what Rust, WorkManager, Room and Jackson look up by name. The app
  then crashes at launch or at sign-in, or cannot list its reminders.
  proguard-rules.pro keeps those names; this fails when one is gone.

Usage: check-apk.py <apk>, with the Android SDK in ANDROID_HOME.
"""

import os
import re
import subprocess
import sys
from pathlib import Path

# SHA-256 of the release certificate. Every APK carries it, so it is public.
CERTIFICATE = "6e64623f91b57d622db7773d8b6af8885aeae074b50e5f69785fd0f5b9dfd141"

# Class, what is looked up in it, and that member as name plus signature.
REQUIRED = [
    # wry reads the sign-in cookies through it from Rust.
    ("com.mirai.miaplusplus.RustWebView", "getCookies", r"getCookies\(.*"),
    # Rust implements it under its JNI name.
    ("com.mirai.miaplusplus.BackgroundSync", "run", r"run\(.*"),
    # WorkManager creates the worker from its class name. It finds the second
    # parameter by type, so that class may have been renamed.
    (
        "com.mirai.miaplusplus.BackgroundWorker",
        "the (Context, WorkerParameters) constructor",
        r"<init>\(Landroid/content/Context;L[^;]+;\)V",
    ),
    # Jackson writes the scheduled reminders from its getters.
    ("app.tauri.notification.PendingNotification", "getId", r"getId\(.*"),
    # Room creates WorkManager's database by reflection.
    ("androidx.work.impl.WorkDatabase_Impl", "the empty constructor", r"<init>\(\)V"),
]
# The manifest keeps this one in every build. When it is not found either, the
# listing was misread, and nothing can be said about the classes above.
CONTROL = ("com.mirai.miaplusplus.MainActivity", "<init>()V")

DIGEST = re.compile(r"certificate SHA-256 digest: ([0-9A-Fa-f]{64})")
LISTED = re.compile(r"^ *(Class descriptor|name|type) *: '(.*)'$", re.MULTILINE)


def tool(name: str) -> str:
    """The newest installed copy of an SDK build tool."""
    folder = Path(os.environ["ANDROID_HOME"], "build-tools")
    copies = sorted(
        folder.glob(f"*/{name}"),
        key=lambda path: [int(number) for number in re.findall(r"\d+", path.parent.name)],
    )
    if not copies:
        raise SystemExit(f"::error::The APK is not checked: there is no {name} in {folder}.")
    return str(copies[-1])


def output(*command: str) -> str:
    """What a tool prints. One that does not work stops the release too, but
    says so instead of passing for a fault in the APK."""
    try:
        done = subprocess.run(command, capture_output=True, encoding="utf-8", errors="replace")
    except OSError as error:
        raise SystemExit(f"::error::The APK is not checked: {command[0]} did not start ({error}).")
    if done.returncode != 0:
        print(done.stdout[-2000:], done.stderr, sep="\n")
        raise SystemExit(
            f"::error::{command[0]} failed on the APK with exit code {done.returncode}. "
            "Its own message is above."
        )
    return done.stdout


def signers(certs: str) -> set[str]:
    """The certificates in what `apksigner verify --print-certs` prints."""
    return {digest.lower() for digest in DIGEST.findall(certs)}


def members_by_class(dump: str) -> dict[str, set[str]]:
    """The classes dexdump lists, each with its members as name plus signature."""
    classes: dict[str, set[str]] = {}
    members: set[str] = set()
    name = ""
    for label, value in LISTED.findall(dump):
        if label == "Class descriptor":
            members = classes.setdefault(value[1:-1].replace("/", "."), set())
        elif label == "name":
            name = value
        else:
            members.add(name + value)
    return classes


def missing(classes: dict[str, set[str]]) -> list[str]:
    """What is looked up by name and no longer there."""
    gone = []
    for name, what, pattern in REQUIRED:
        if name not in classes:
            gone.append(name)
        elif not any(re.fullmatch(pattern, member) for member in classes[name]):
            gone.append(f"{what} of {name}")
    return gone


def main(apk: str) -> None:
    certs = output(tool("apksigner"), "verify", "--print-certs", apk)
    print(certs)
    found = signers(certs)
    if found != {CERTIFICATE}:
        raise SystemExit(
            f"::error::The APK's certificate is {', '.join(sorted(found)) or 'not listed'}, "
            f"not the release certificate {CERTIFICATE}. Installed copies could not update to it."
        )

    classes = members_by_class(output(tool("dexdump"), apk))
    if CONTROL[1] not in classes.get(CONTROL[0], ()):
        raise SystemExit(
            "::error::The APK is not checked for shrinking: dexdump's listing could not be read."
        )
    gone = missing(classes)
    if gone:
        raise SystemExit(
            f"::error::Shrinking removed or renamed {'; '.join(gone)}. "
            "Keep it in src-tauri/gen/android/app/proguard-rules.pro."
        )
    print(f"Signed with the release certificate, and all {len(REQUIRED)} names are kept.")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: check-apk.py <apk>")
    main(sys.argv[1])
