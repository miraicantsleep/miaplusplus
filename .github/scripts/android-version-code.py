"""Print the Android versionCode for a release tag.

versionCode = major*10_000_000 + minor*100_000 + patch*1_000 + pre, where
pre is N for alpha.N (0-499), 500+N for beta.N (500-998) and 999 for a
stable release, so every tag in release order gets a higher code (Android refuses to install an APK
with a lower one over the current app). Tauri's own default ignores the
pre-release part, which would give every alpha of a version the same code.
"""

import re
import sys

TAG = re.compile(r"v?(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta)\.(\d+))?")


def version_code(tag: str) -> int:
    match = TAG.fullmatch(tag.strip())
    if not match:
        raise ValueError(f"not a release tag: {tag!r}")
    major, minor, patch, channel, pre = match.groups()
    major, minor, patch = int(major), int(minor), int(patch)
    if channel is None:
        pre = 999
    elif channel == "alpha":
        pre = int(pre) if int(pre) < 500 else None
    else:
        pre = 500 + int(pre) if int(pre) < 499 else None
    if pre is None or minor > 99 or patch > 99:
        raise ValueError(f"{tag!r} does not fit the versionCode scheme")
    return major * 10_000_000 + minor * 100_000 + patch * 1_000 + pre


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: android-version-code.py <tag>")
    try:
        print(version_code(sys.argv[1]))
    except ValueError as error:
        sys.exit(str(error))
