import subprocess
import sys
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("android-version-code.py")


def version_code(tag: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(SCRIPT), tag], capture_output=True, text=True
    )


class AndroidVersionCode(unittest.TestCase):
    RELEASE_ORDER = [
        ("v0.1.0-alpha.9", 100009),
        ("v0.1.0", 100999),
        ("v0.2.0-alpha.20", 200020),
        ("v0.2.0-beta.1", 200501),
        ("v0.2.0-beta.3", 200503),
        ("v0.2.0", 200999),
        ("v1.0.0", 10000999),
    ]

    def test_codes_follow_the_release_order(self):
        codes = []
        for tag, expected in self.RELEASE_ORDER:
            result = version_code(tag)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(int(result.stdout), expected, tag)
            codes.append(expected)
        self.assertEqual(codes, sorted(set(codes)))

    def test_accepts_a_tag_without_the_v(self):
        self.assertEqual(int(version_code("0.1.0-alpha.10").stdout), 100010)

    def test_rejects_what_it_cannot_order(self):
        for tag in ["v0.1.0-rc", "v0.1.0-alpha", "v0.1.0-alpha.500", "v0.1.0-beta.499", "v0.100.0", "v1.0", "main"]:
            self.assertNotEqual(version_code(tag).returncode, 0, tag)


if __name__ == "__main__":
    unittest.main()
