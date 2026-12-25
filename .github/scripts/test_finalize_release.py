import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).with_name("finalize-release.py")
ENV = {"TAG": "v0.2.0-alpha.1", "REPO": "owner/name", "RELEASE_ID": "7", "DRY_RUN": "1"}

spec = importlib.util.spec_from_file_location("finalize_release", SCRIPT)
finalize = importlib.util.module_from_spec(spec)
with mock.patch.dict(os.environ, ENV):
    spec.loader.exec_module(finalize)

WINDOWS = [
    "MIA++_0.2.0-alpha.1_x64-setup.exe",
    "MIA++_0.2.0-alpha.1_x64-setup.exe.sig",
    "MIA++_0.2.0-alpha.1_x64-portable.zip",
]
LINUX = [
    "MIA++_0.2.0-alpha.1_amd64.AppImage",
    "MIA++_0.2.0-alpha.1_amd64.AppImage.sig",
    "MIA++_0.2.0-alpha.1_amd64.deb",
    "MIA++_0.2.0-alpha.1_amd64.deb.sig",
]
MACOS = [
    "MIA++_0.2.0-alpha.1_universal.dmg",
    "MIA++_0.2.0-alpha.1_universal.app.tar.gz",
    "MIA++_0.2.0-alpha.1_universal.app.tar.gz.sig",
]
ANDROID = [
    "MIA++_0.2.0-alpha.1_android.apk",
    "MIA++_0.2.0-alpha.1_android.apk.sig",
]
EVERYTHING = [*WINDOWS, *LINUX, *MACOS, *ANDROID]


class MissingFiles(unittest.TestCase):
    def test_a_whole_release_misses_nothing(self):
        self.assertEqual(finalize.missing_files(EVERYTHING), [])

    def test_a_platform_left_out_whole_is_not_missing(self):
        for platform in [WINDOWS, LINUX, MACOS, ANDROID]:
            self.assertEqual(finalize.missing_files(platform), [])
            self.assertEqual(finalize.missing_files(set(EVERYTHING) - set(platform)), [])

    def test_names_every_bundle_without_its_signature(self):
        signatures = {name for name in EVERYTHING if name.endswith(".sig")}
        self.assertEqual(len(signatures), 5)
        for signature in signatures:
            self.assertEqual(finalize.missing_files(set(EVERYTHING) - {signature}), [signature])
        self.assertEqual(
            finalize.missing_files(set(EVERYTHING) - signatures), sorted(signatures)
        )

    def test_a_disk_image_needs_the_archive_the_updater_installs(self):
        image, archive, signature = MACOS
        self.assertEqual(finalize.missing_files([image]), [archive, signature])
        # As when a build tool starts to name it differently.
        self.assertEqual(finalize.missing_files([image, "MIA++.app.tar.gz"]), [archive, signature])


class Main(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(folder.name)

    def run_on(self, names: list[str], **env: str) -> list[tuple]:
        """Runs main against a release with these files; returns the gh calls."""
        calls = []

        def gh(*args: str) -> str:
            calls.append(args)
            if args[-1].endswith("/assets?per_page=100"):
                return json.dumps([{"name": name, "id": i} for i, name in enumerate(names)])
            if "/releases/assets/" in args[-1]:
                return f"signature of {names[int(args[-1].rsplit('/', 1)[1])]}\n"
            return json.dumps({"body": None})

        with (
            mock.patch.object(finalize, "gh", gh),
            mock.patch.dict(os.environ, {**ENV, **env}),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            finalize.main()
        return calls

    def test_writes_every_platform_of_a_whole_release(self):
        self.run_on(EVERYTHING)
        manifest = json.loads((self.folder / "latest.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["version"], "0.2.0-alpha.1")
        keys = [key for _, keys in finalize.BUNDLES for key in keys]
        self.assertEqual(sorted(manifest["platforms"]), sorted(keys))
        self.assertEqual(
            manifest["platforms"]["android-armv7"],
            {
                "signature": "signature of MIA++_0.2.0-alpha.1_android.apk.sig",
                "url": "https://github.com/owner/name/releases/download/v0.2.0-alpha.1/"
                "MIA%2B%2B_0.2.0-alpha.1_android.apk",
            },
        )

    def test_finishes_a_release_without_a_platform(self):
        self.run_on([*WINDOWS, *LINUX, *MACOS])
        manifest = json.loads((self.folder / "latest.json").read_text(encoding="utf-8"))
        systems = {key.split("-")[0] for key in manifest["platforms"]}
        self.assertEqual(systems, {"windows", "linux", "darwin"})
        self.assertIn("### Install (macOS)", manifest["notes"])
        self.assertNotIn("### Install (Android)", manifest["notes"])

    def test_the_draft_keeps_its_tag_when_the_notes_are_written(self):
        *_, upload, notes = self.run_on(EVERYTHING, DRY_RUN="")
        self.assertEqual(upload[:4], ("release", "upload", ENV["TAG"], "latest.json"))
        self.assertIn("PATCH", notes)
        self.assertIn(f"tag_name={ENV['TAG']}", notes)
        self.assertIn("body=@notes.md", notes)

    def test_stops_before_writing_anything_when_a_file_is_missing(self):
        with self.assertRaises(SystemExit) as stopped:
            self.run_on([name for name in EVERYTHING if name != ANDROID[1]])
        self.assertIn(ANDROID[1], str(stopped.exception.code))
        self.assertEqual(list(self.folder.iterdir()), [])

    def test_a_refused_request_says_why(self):
        # A process that ends the way gh does when the token may not do this.
        refused = "import sys; sys.exit('gh: Resource not accessible by integration (HTTP 403)')"
        run = subprocess.run
        with (
            mock.patch.object(
                finalize.subprocess,
                "run",
                lambda _, **options: run([sys.executable, "-c", refused], **options),
            ),
            self.assertRaises(SystemExit) as stopped,
        ):
            finalize.gh("api", "repos/owner/name/releases/7")
        self.assertIn("HTTP 403", stopped.exception.code)
        self.assertIn("api repos/owner/name/releases/7", stopped.exception.code)


if __name__ == "__main__":
    unittest.main()
