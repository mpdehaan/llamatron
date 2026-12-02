# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""Every tracked Rust, Python and shell file starts with llamatron's license header, below a #! line where it has one;
every shell script starts with #!/bin/sh and is named with underscores; and no folder whose name starts with a dot is
tracked but .claude/ (.claude/COMPLIANCE.md and .claude/rules/STYLE.md). The retired Python in development/py_legacy/ is frozen
and left as it is."""

import pathlib
import subprocess
import unittest

TOP = pathlib.Path(__file__).resolve().parent.parent.parent.parent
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
FROZEN = "development/py_legacy/"
ENCODING = "utf-8"
GIT, LIST_FILES = "git", "ls-files"
DOT, HYPHEN, FOLDER_SEPARATOR = ".", "-", "/"
DOT_FOLDERS_ALLOWED = (".claude",)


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


    def test_every_script_is_named_with_underscores(self):
        for path in tracked_code():
            name = pathlib.PurePosixPath(path).name
            if name.endswith(SCRIPT_SUFFIX):
                with self.subTest(path=path):
                    self.assertNotIn(HYPHEN, name)

    def test_no_dot_folder_is_tracked_but_the_rules(self):
        listed = subprocess.run([GIT, LIST_FILES], cwd=TOP, capture_output=True, text=True, check=True)
        for path in listed.stdout.split():
            folders = path.split(FOLDER_SEPARATOR)[:-1]
            dotted = [folder for folder in folders if folder.startswith(DOT) and folder not in DOT_FOLDERS_ALLOWED]
            with self.subTest(path=path):
                self.assertEqual(dotted, [])


if __name__ == "__main__":
    unittest.main()
