# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""The comparisons hold a set changed since the freeze to llamatron's own recorded answer: an answer recorded for a set
reads back while the set stands as it was, and no longer once the set changes, so that a changed set fails until its
answer is recorded again."""

import importlib.util
import pathlib
import shutil
import unittest

TOP = pathlib.Path(__file__).resolve().parent.parent.parent
TOOL = TOP / "internal_tools" / "compare_llamatron.py"
SPEC = importlib.util.spec_from_file_location("compare_llamatron", TOOL)
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)
# A working folder of the test's own, git-ignored, and the made-up step, set and answer it records.
WORKING = TOP / ".cache" / "test_compare_answers"
STEP = "render"
SET_NAME = "made_up.yml"
ANSWER = "the made-up set's notes"
EXAMPLES_FOLDER = COMPARE.EXAMPLES.name
ANSWERS_FOLDER = COMPARE.OWN_ANSWERS.name


class RecordedAnswersTest(unittest.TestCase):
    """What the comparisons record, read back as they hold a set to it."""

    def setUp(self):
        shutil.rmtree(WORKING, ignore_errors=True)
        (WORKING / EXAMPLES_FOLDER).mkdir(parents=True)
        self.saved = (COMPARE.OWN_ANSWERS, COMPARE.TOP, COMPARE.EXAMPLES)
        COMPARE.OWN_ANSWERS, COMPARE.TOP, COMPARE.EXAMPLES = WORKING / ANSWERS_FOLDER, WORKING, WORKING / EXAMPLES_FOLDER
        self.set_path = WORKING / EXAMPLES_FOLDER / SET_NAME
        self.set_path.write_text(SET_NAME)

    def tearDown(self):
        COMPARE.OWN_ANSWERS, COMPARE.TOP, COMPARE.EXAMPLES = self.saved
        shutil.rmtree(WORKING, ignore_errors=True)

    def test_a_recorded_answer_holds_the_set_until_it_changes(self):
        self.assertIsNone(COMPARE.own_answer(STEP, self.set_path))
        COMPARE.record_answers(STEP, {self.set_path: ANSWER})
        self.assertEqual(COMPARE.own_answer(STEP, self.set_path), ANSWER)
        self.set_path.write_text(SET_NAME + SET_NAME)
        self.assertIsNone(COMPARE.own_answer(STEP, self.set_path))


if __name__ == "__main__":
    unittest.main()
