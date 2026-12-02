# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""The check of named values reports exactly the lines of a sample of Rust that type a value in place.

The sample, `data/named_values_sample.py`, marks each line the check must report with the comment `flagged`; the
program's Rust has a check of its own, tested beside it in `development/checks`.
"""

import importlib.util
import pathlib
import unittest

HERE = pathlib.Path(__file__).resolve().parent
TOOL = HERE.parent.parent / "development/scripts" / "check_named_values.py"
SAMPLES = (HERE / "data" / "named_values_sample.py",)
# The comment each sample marks a line the check must report with, in its language.
FLAGGED_MARKS = {".rs": "// flagged", ".py": "# flagged"}
SPEC = importlib.util.spec_from_file_location("check_named_values", TOOL)
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)


class NamedValuesTest(unittest.TestCase):
    """What the check reports of the sample, line by line."""

    def test_exactly_the_marked_lines_are_reported(self):
        for sample in SAMPLES:
            python = CHECK.is_python(str(sample))
            text = sample.read_text()
            definitions = CHECK.definition_lines(text, python)
            reported, marked = set(), set()
            for number, line in enumerate(text.splitlines(), 1):
                if FLAGGED_MARKS[sample.suffix] in line:
                    marked.add(number)
                if number not in definitions and CHECK.breakages(line, python):
                    reported.add(number)
            self.assertEqual(reported, marked, sample.name)

    def test_the_places_that_define_names_are_passed_over(self):
        self.assertTrue(CHECK.passed_over("src/names/src/lib.rs"))
        self.assertFalse(CHECK.passed_over("src/tracker/src/playback/sound_spec.rs"))


if __name__ == "__main__":
    unittest.main()
