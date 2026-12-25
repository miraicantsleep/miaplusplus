import os
import re
import shutil
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

WORKFLOW = Path(__file__).parents[1] / "workflows" / "release.yml"

# Stands in for GitHub's command line tool: it notes each call, prints LISTED
# as the releases the step asked for, and gives a new release the id 42.
GH = """\
#!/bin/sh
echo "$*" >> calls
case "$*" in
  *POST*) echo 42 ;;
  *) printf '%s' "$LISTED"; exit "$LIST_EXIT" ;;
esac
"""


def script(name: str) -> str:
    """The shell script of the step with this name."""
    step = WORKFLOW.read_text(encoding="utf-8").split(f"- name: {name}\n", 1)[1]
    run = re.search(r"^( *)run: \|\n((?:\1 +.*\n|\n)+)", step, re.MULTILINE)
    return textwrap.dedent(run[2])


# Outside Git Bash, the `bash` that Windows finds is the one for WSL.
@unittest.skipIf(os.name == "nt" and "MSYSTEM" not in os.environ, "needs Git Bash")
class DraftRelease(unittest.TestCase):
    """The plan job gives a tag one draft, which every platform uploads to."""

    def run_step(self, tag: str = "v0.1.0-alpha.9", listed: str = "", list_exit: int = 0):
        """Runs the step; returns its exit code, its outputs and the gh calls."""
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            (folder / "gh").write_text(GH, encoding="utf-8", newline="\n")
            (folder / "gh").chmod(0o755)
            step = script("Create or reuse the draft release")
            (folder / "step.sh").write_text(step, encoding="utf-8", newline="\n")
            (folder / "output").touch()
            env = {
                "PATH": os.pathsep.join([name, os.environ["PATH"]]),
                "REPO": "owner/name",
                "TAG": tag,
                "GITHUB_OUTPUT": "output",
                "LISTED": listed,
                "LIST_EXIT": str(list_exit),
            }
            # How GitHub runs a step that names no shell: without pipefail.
            done = subprocess.run(
                [shutil.which("bash"), "-e", "step.sh"],
                cwd=folder,
                env={**os.environ, **env},
                capture_output=True,
            )
            calls = (folder / "calls").read_text(encoding="utf-8").splitlines()
            return done.returncode, (folder / "output").read_text(encoding="utf-8"), calls

    def test_creates_a_draft_for_a_tag_without_one(self):
        # Only a pre-release of 1.0 or later is marked as one.
        for tag, prerelease in [
            ("v0.1.0-alpha.9", "false"),
            ("v0.2.0", "false"),
            ("v1.0.0-beta.1", "true"),
            ("v1.0.0", "false"),
        ]:
            with self.subTest(tag):
                code, output, (_, create) = self.run_step(tag)
                self.assertEqual((code, output), (0, "id=42\n"))
                self.assertIn(f"tag_name={tag} ", create)
                self.assertIn(f"draft=true -F prerelease={prerelease} ", create)

    def test_reuses_the_draft_of_an_earlier_run(self):
        for listed in ["7 true\n", "7 true\n8 true\n"]:
            code, output, calls = self.run_step(listed=listed)
            self.assertEqual((code, output, len(calls)), (0, "id=7\n", 1))

    def test_leaves_a_published_release_alone(self):
        code, output, calls = self.run_step(listed="7 false\n")
        self.assertEqual((code, output, len(calls)), (1, "", 1))

    def test_starts_no_second_draft_when_the_releases_cannot_be_listed(self):
        code, output, calls = self.run_step(list_exit=1)
        self.assertEqual((code, output, len(calls)), (1, "", 1))


if __name__ == "__main__":
    unittest.main()
