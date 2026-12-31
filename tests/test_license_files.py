"""Checks that the two license files at the repo root are present and carry their license text.

Standard library only. Reads two local license files and nothing else.
"""
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent


class LicenseFilesTest(unittest.TestCase):
    def read_license(self, name):
        path = REPO_ROOT / name
        self.assertTrue(path.is_file(), f"{name} should exist at the repo root")
        text = path.read_text(encoding="utf-8")
        self.assertTrue(text.strip(), f"{name} should not be empty")
        return text

    def test_mit_license_has_mit_text(self):
        text = self.read_license("LICENSE-MIT")
        self.assertIn("MIT License", text)
        self.assertIn("Permission is hereby granted, free of charge", text)

    def test_apache_license_has_apache_text(self):
        text = self.read_license("LICENSE-APACHE")
        self.assertIn("Apache License", text)
        self.assertIn("Version 2.0, January 2004", text)


if __name__ == "__main__":
    unittest.main()
