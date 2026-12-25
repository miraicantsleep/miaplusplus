import json
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "set-version.mjs"
FILES = [
    "package.json",
    "src-tauri/tauri.conf.json",
    "src-tauri/Cargo.toml",
    "src-tauri/Cargo.lock",
]
NEW = "9.8.7-beta.6"


class SetVersion(unittest.TestCase):
    """Runs the tool on copies of the real files."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for name in FILES:
            (self.root / name).parent.mkdir(exist_ok=True)
            shutil.copyfile(ROOT / name, self.root / name)
        self.before = self.read()

    def read(self) -> dict[str, bytes]:
        return {name: (self.root / name).read_bytes() for name in FILES}

    def run_tool(self, *args: str) -> subprocess.CompletedProcess:
        return subprocess.run(
            [shutil.which("bun"), str(SCRIPT), *args],
            cwd=self.root,
            capture_output=True,
            text=True,
            encoding="utf-8",
        )

    def test_writes_one_line_in_each_file(self):
        result = self.run_tool(NEW)
        self.assertEqual(result.returncode, 0, result.stderr)
        after = self.read()
        for name in FILES:
            old, new = self.before[name].splitlines(True), after[name].splitlines(True)
            self.assertEqual(len(old), len(new), name)
            changed = [line for was, line in zip(old, new) if was != line]
            self.assertEqual(len(changed), 1, name)
            self.assertIn(NEW.encode(), changed[0], name)

        lock = tomllib.loads(after["src-tauri/Cargo.lock"].decode())
        app = [package for package in lock["package"] if package["name"] == "miaplusplus"]
        self.assertEqual([package["version"] for package in app], [NEW])
        manifest = tomllib.loads(after["src-tauri/Cargo.toml"].decode())
        self.assertEqual(manifest["package"]["version"], NEW)
        for name in FILES[:2]:
            self.assertEqual(json.loads(after[name])["version"], NEW)

    def test_check_passes_when_the_files_agree(self):
        self.assertEqual(self.run_tool(NEW).returncode, 0)
        result = self.run_tool("--check")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(NEW, result.stdout)

    def test_check_fails_when_any_one_file_differs(self):
        self.assertEqual(self.run_tool(NEW).returncode, 0)
        for name in FILES:
            with self.subTest(name):
                path = self.root / name
                agreeing = path.read_bytes()
                path.write_bytes(agreeing.replace(NEW.encode(), b"1.2.3"))
                result = self.run_tool("--check")
                self.assertNotEqual(result.returncode, 0)
                self.assertRegex(result.stderr, rf"{name}\s+1\.2\.3")
                path.write_bytes(agreeing)

    def test_refuses_what_no_release_tag_can_say(self):
        for args in [(), ("v1.2.3",), ("1.2",), ("--chek",), ("1.2.3", "1.2.4")]:
            with self.subTest(args):
                result = self.run_tool(*args)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("Usage: bun run version", result.stderr)
        self.assertEqual(self.read(), self.before)

    def test_changes_nothing_when_a_file_does_not_hold_the_app_version(self):
        for name, old, new in [
            ("src-tauri/Cargo.lock", b'"miaplusplus"', b'"renamed"'),
            ("src-tauri/Cargo.toml", b"\nversion = ", b"\n[dependencies.other]\nversion = "),
        ]:
            with self.subTest(name):
                path = self.root / name
                path.write_bytes(self.before[name].replace(old, new, 1))
                before = self.read()
                result = self.run_tool(NEW)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(name, result.stderr)
                self.assertEqual(self.read(), before)
                path.write_bytes(self.before[name])


if __name__ == "__main__":
    unittest.main()
