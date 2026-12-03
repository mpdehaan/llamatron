# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""The shell command check refuses what B4 forbids and passes what only looks like it: a build chained with another
command and a redirect into the repository are refused; a > inside a quoted search pattern, a build alone and a
redirect into the scratch folder pass.
"""

import importlib.util
import os
import pathlib
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
TOP = HERE.parent.parent.parent
TOOL = TOP / "development/scripts" / "check_shell_command.py"
SPEC = importlib.util.spec_from_file_location("check_shell_command", TOOL)
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)

# Commands the check refuses.
CHAINED_BUILD = "sh build.sh; git status"
REDIRECT_INTO_REPOSITORY = "echo text > src/written.rs"
# Commands the check passes.
QUOTED_ARROW = 'grep -n "(MORPH_TO, Edit::Enter) =>" src/tracker/src/pages/arrange/clip_page.rs'
BUILD_ALONE = "sh build.sh > /tmp/claude/llamatron/build.log 2>&1"
SED_ON_A_SCRATCH_FILE = "sed -i '' 's/\"Old\"/\"New\"/' /tmp/claude/llamatron/scripts/rename.py"
# A command the check refuses: an edit in place of a file of the repository.
SED_ON_A_REPOSITORY_FILE = "sed -i '' 's/old/new/' README.md"
# A file of code, a build's stamp, and two times in seconds, the second before the first.
CODE_FILE = "code.rs"
STAMP = "built_at"
EARLIER = 2000
EARLIEST = 1000


class ShellCommandTest(unittest.TestCase):
    """What the check makes of each command, run from the top folder."""

    def test_a_chained_build_and_a_write_into_the_repository_are_refused(self):
        for command in (CHAINED_BUILD, REDIRECT_INTO_REPOSITORY, SED_ON_A_REPOSITORY_FILE):
            self.assertIsNotNone(CHECK.refusal(command, str(TOP)), command)

    def test_a_quoted_arrow_a_build_alone_and_an_edit_of_a_scratch_file_pass(self):
        for command in (QUOTED_ARROW, BUILD_ALONE, SED_ON_A_SCRATCH_FILE):
            self.assertIsNone(CHECK.refusal(command, str(TOP)), command)


class OldBuildTest(unittest.TestCase):
    """Whether a build is older than the code, in a folder made for the test."""

    def test_a_build_is_older_than_code_changed_after_it_and_where_there_is_none(self):
        with tempfile.TemporaryDirectory() as folder:
            top = pathlib.Path(folder)
            code = top / CODE_FILE
            code.touch()
            stamp = top / STAMP
            self.assertTrue(CHECK.is_older(stamp, [top]))
            stamp.touch()
            os.utime(code, (EARLIER, EARLIER))
            self.assertFalse(CHECK.is_older(stamp, [top]))
            os.utime(stamp, (EARLIEST, EARLIEST))
            self.assertTrue(CHECK.is_older(stamp, [top]))


if __name__ == "__main__":
    unittest.main()
