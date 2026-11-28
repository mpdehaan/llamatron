# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""Every tracked Rust, Python and shell file starts with llamatron's license header, below a #! line where it has one,
and every shell script starts with #!/bin/sh (.claude/COMPLIANCE.md and .claude/rules/STYLE.md). The retired Python
in py_legacy/ is frozen and left as it is."""

import pathlib
import subprocess
import unittest

TOP = pathlib.Path(__file__).resolve().parent.parent.parent
HEADER = (
    "llamatron: a music program",
    "Copyright (C) 2026  Michael DeHaan",
    "SPDX-License-Identifier: GPL-3.0-or-later",
)
RUST_SUFFIX = ".rs"
SCRIPT_SUFFIX = ".sh"
CODE_PATTERNS = ("*" + RUST_SUFFIX, "*.py", "*" + SCRIPT_SUFFIX)
RUST_COMMENT = "//"
OTHER_COMMENT = "#"
INTERPRETER_MARK = "#!"
SCRIPT_INTERPRETER = "#!/bin/sh"
FROZEN = "py_legacy/"
ENCODING = "utf-8"
GIT, LIST_FILES = "git", "ls-files"


def tracked_code():
    """Return every tracked code file but the frozen Python's, by its path from the top folder."""
    listed = subprocess.run([GIT, LIST_FILES, *CODE_PATTERNS], cwd=TOP, capture_output=True, text=True, check=True)
    return [path for path in listed.stdout.split() if not path.startswith(FROZEN)]


def header_of(path):
    """Return a file's first lines after its #! line, as many as the header has."""
    lines = (TOP / path).read_text(encoding=ENCODING).split("\n")
    if lines and lines[0].startswith(INTERPRETER_MARK):
        lines = lines[1:]
    return lines[:len(HEADER)]


class FileHeadersTest(unittest.TestCase):
    """The license header and the scripts' first line, file by file."""

    def test_every_code_file_starts_with_the_license_header(self):
        for path in tracked_code():
            comment = RUST_COMMENT if path.endswith(RUST_SUFFIX) else OTHER_COMMENT
            wanted = ["{} {}".format(comment, line) for line in HEADER]
            with self.subTest(path=path):
                self.assertEqual(header_of(path), wanted)

    def test_every_script_starts_with_bin_sh(self):
        for path in tracked_code():
            if not path.endswith(SCRIPT_SUFFIX):
                continue
            first = (TOP / path).read_text(encoding=ENCODING).split("\n")[0]
            with self.subTest(path=path):
                self.assertEqual(first, SCRIPT_INTERPRETER)


if __name__ == "__main__":
    unittest.main()
