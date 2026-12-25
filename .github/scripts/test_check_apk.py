import contextlib
import importlib.util
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).with_name("check-apk.py")
spec = importlib.util.spec_from_file_location("check_apk", SCRIPT)
check_apk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_apk)

# What `apksigner verify --print-certs` prints.
CERTS = f"""\
Signer #1 certificate DN: CN=MIA++
Signer #1 certificate SHA-256 digest: {check_apk.CERTIFICATE}
Signer #1 certificate SHA-1 digest: 0123456789abcdef0123456789abcdef01234567
Signer #1 certificate MD5 digest: 0123456789abcdef0123456789abcdef
"""

STRING = "Ljava/lang/String;"
CONTEXT = "Landroid/content/Context;"
KEPT = {
    "com.mirai.miaplusplus.MainActivity": [("<init>", "()V")],
    "com.mirai.miaplusplus.RustWebView": [("getCookies", f"({STRING}){STRING}")],
    "com.mirai.miaplusplus.BackgroundSync": [("run", f"({CONTEXT}{STRING}){STRING}")],
    "com.mirai.miaplusplus.BackgroundWorker": [
        ("<init>", f"({CONTEXT}Landroidx/work/WorkerParameters;)V")
    ],
    "app.tauri.notification.PendingNotification": [("getId", "()I")],
    "androidx.work.impl.WorkDatabase_Impl": [("<init>", "()V")],
}


def dump(classes: dict) -> str:
    """These classes as dexdump lists them, each with a field called `getId`."""
    lines = ["Processing 'app.apk'...", "Opened 'app.apk', DEX version '037'"]
    for index, (name, methods) in enumerate(classes.items()):
        descriptor = f"L{name.replace('.', '/')};"
        lines += [
            f"Class #{index}            -",
            f"  Class descriptor  : '{descriptor}'",
            "  Access flags      : 0x0011 (PUBLIC FINAL)",
            "  Superclass        : 'Ljava/lang/Object;'",
            "  Interfaces        -",
            "  Static fields     -",
            "  Instance fields   -",
            f"    #0              : (in {descriptor})",
            "      name          : 'getId'",
            "      type          : 'I'",
            "      access        : 0x0012 (PRIVATE FINAL)",
            "  Direct methods    -",
        ]
        for number, (method, signature) in enumerate(methods):
            lines += [
                f"    #{number}              : (in {descriptor})",
                f"      name          : '{method}'",
                f"      type          : '{signature}'",
                "      access        : 0x0001 (PUBLIC)",
                "      code          -",
                "      registers     : 2",
            ]
        lines += ["  Virtual methods   -", "  source_file_idx   : 3 (SourceFile)", ""]
    return "\n".join(lines) + "\n"


class CheckApk(unittest.TestCase):
    def check(self, certs: str = CERTS, listing: str = dump(KEPT)) -> str:
        """Runs the check on what the two tools print, and returns its log."""
        printed = {"apksigner": certs, "dexdump": listing}
        log = io.StringIO()
        with (
            mock.patch.object(check_apk, "tool", lambda name: name),
            mock.patch.object(check_apk, "output", lambda tool, *_: printed[tool]),
            contextlib.redirect_stdout(log),
        ):
            check_apk.main("app.apk")
        return log.getvalue()

    def problem(self, **printed: str) -> str:
        with self.assertRaises(SystemExit) as stopped:
            self.check(**printed)
        self.assertTrue(stopped.exception.code.startswith("::error::"))
        return stopped.exception.code

    def test_accepts_the_release_certificate_and_every_kept_name(self):
        self.assertIn(check_apk.CERTIFICATE, self.check())

    def test_refuses_any_other_certificate(self):
        other = "0" * 64
        replaced = CERTS.replace(check_apk.CERTIFICATE, other)
        for certs in [replaced, CERTS + replaced]:
            self.assertIn(other, self.problem(certs=certs))
        self.assertIn("certificate is not listed", self.problem(certs=""))

    def test_names_what_shrinking_removed_or_renamed(self):
        for name in sorted(KEPT.keys() - {check_apk.CONTROL[0]}):
            with self.subTest(name):
                removed = {kept: methods for kept, methods in KEPT.items() if kept != name}
                self.assertIn(name, self.problem(listing=dump(removed)))
                # The class survives, but not what is looked up in it.
                renamed = {**KEPT, name: [("a", "()V")]}
                self.assertIn(name, self.problem(listing=dump(renamed)))

    def test_the_worker_may_take_a_renamed_parameters_class(self):
        constructor = ("<init>", f"({CONTEXT}La/b;)V")
        self.check(listing=dump({**KEPT, "com.mirai.miaplusplus.BackgroundWorker": [constructor]}))

    def test_a_listing_it_cannot_read_is_not_called_a_missing_class(self):
        for listing in ["", "another layout", dump(KEPT).replace(" name ", " called ")]:
            problem = self.problem(listing=listing)
            self.assertIn("could not be read", problem)
            self.assertNotIn("removed", problem)


class Tools(unittest.TestCase):
    """A tool that does not work is reported as that."""

    def problem(self, call, *args: str) -> str:
        with (
            self.assertRaises(SystemExit) as stopped,
            contextlib.redirect_stdout(io.StringIO()) as log,
        ):
            call(*args)
        return log.getvalue() + stopped.exception.code

    def test_takes_the_newest_build_tools_that_have_it(self):
        with (
            tempfile.TemporaryDirectory() as sdk,
            mock.patch.dict(os.environ, {"ANDROID_HOME": sdk}),
        ):
            for version in ["9.0.0", "36.1.0", "36.0.0"]:
                (Path(sdk) / "build-tools" / version).mkdir(parents=True)
                (Path(sdk) / "build-tools" / version / "dexdump").touch()
            (Path(sdk) / "build-tools" / "37.0.0").mkdir()
            self.assertEqual(Path(check_apk.tool("dexdump")).parent.name, "36.1.0")
            self.assertIn("no apksigner", self.problem(check_apk.tool, "apksigner"))

    def test_returns_what_the_tool_prints(self):
        self.assertEqual(check_apk.output(sys.executable, "-c", "print('ok')").strip(), "ok")

    def test_quotes_a_tool_that_fails(self):
        code = "import sys; print('DOES NOT VERIFY', file=sys.stderr); sys.exit(3)"
        problem = self.problem(check_apk.output, sys.executable, "-c", code)
        self.assertIn("DOES NOT VERIFY", problem)
        self.assertIn("exit code 3", problem)

    def test_names_a_tool_that_does_not_start(self):
        self.assertIn("no-such-tool did not start", self.problem(check_apk.output, "no-such-tool"))


if __name__ == "__main__":
    unittest.main()
