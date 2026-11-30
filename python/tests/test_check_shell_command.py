# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""The shell command check refuses what B4 forbids and passes what only looks like it: a build chained with another
command and a redirect into the repository are refused; a > inside a quoted search pattern, a build alone and a
redirect into the scratch folder pass.
"""

import importlib.util
import pathlib
import unittest

HERE = pathlib.Path(__file__).resolve().parent
TOP = HERE.parent.parent
TOOL = TOP / "internal_tools" / "check_shell_command.py"
SPEC = importlib.util.spec_from_file_location("check_shell_command", TOOL)
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)

# Commands the check refuses.
CHAINED_BUILD = "sh build.sh; git status"
REDIRECT_INTO_REPOSITORY = "echo text > src/written.rs"
# Commands the check passes.
QUOTED_ARROW = 'grep -n "(MORPH_TO, Edit::Enter) =>" src/tracker/src/screens/arrange/clip_page.rs'
BUILD_ALONE = "sh build.sh > /tmp/claude/llamatron/build.log 2>&1"


class ShellCommandTest(unittest.TestCase):
    """What the check makes of each command, run from the top folder."""

    def test_a_chained_build_and_a_write_into_the_repository_are_refused(self):
        for command in (CHAINED_BUILD, REDIRECT_INTO_REPOSITORY):
            self.assertIsNotNone(CHECK.refusal(command, str(TOP)), command)

    def test_a_quoted_arrow_and_a_build_alone_pass(self):
        for command in (QUOTED_ARROW, BUILD_ALONE):
            self.assertIsNone(CHECK.refusal(command, str(TOP)), command)


if __name__ == "__main__":
    unittest.main()
