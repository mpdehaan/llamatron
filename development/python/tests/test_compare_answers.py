# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""The comparisons hold a set changed since the freeze to llamatron's own recorded answers: a set's notes read back
whole, any other step holds only the very answer its checksum was taken of, a saved set is held to the set's own file
whatever its formatting, and a set with no recorded answer is held to nothing."""

import importlib.util
import pathlib
import shutil
import sys
import unittest

TOP = pathlib.Path(__file__).resolve().parent.parent.parent.parent
TOOL = TOP / "development/scripts" / "compare_llamatron.py"
SPEC = importlib.util.spec_from_file_location("compare_llamatron", TOOL)
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)
TOOLS_PACKAGE = TOP / "development" / "python" / "src"
sys.path.insert(0, str(TOOLS_PACKAGE))
from llamatron_tools import stored_answers  # noqa: E402
# A working folder of the test's own, git-ignored, and the made-up set it records answers for.
WORKING = TOP / ".cache" / "test_compare_answers"
SET_NAME = "made_up.yml"
# The step whose answer is stored whole, one whose answer is the set's own text, and one held by its checksum.
NOTES_STEP = stored_answers.NOTES_STEP
SET_STEP = "save"
CHECKSUM_STEP = "player"
# The made-up set as llamatron saves it, the same set formatted another way, and a set holding other data.
SET_TEXT = "title: made up\ntempo: 120"
SET_REFORMATTED = 'title: "made up"\ntempo: 120'
OTHER_SET = "title: made up\ntempo: 90"
# Made-up notes, and the same notes with one more.
NOTES = "song made_up\n0 1/16 36 94"
OTHER_NOTES = NOTES + "\n1/2 9/16 36 96"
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
        self.set_path.write_text(SET_TEXT + stored_answers.LINE_END)

    def tearDown(self):
        COMPARE.OWN_ANSWERS, COMPARE.TOP, COMPARE.EXAMPLES = self.saved
        shutil.rmtree(WORKING, ignore_errors=True)

    def holds(self, step, answer):
        """Return whether the answer recorded for a step on the made-up set holds an answer."""
        return COMPARE.same_answer(step, COMPARE.own_answer(step, self.set_path), answer)

    def test_a_set_with_no_recorded_answer_is_held_to_nothing(self):
        for step in (NOTES_STEP, SET_STEP, CHECKSUM_STEP):
            self.assertIsNone(COMPARE.own_answer(step, self.set_path))

    def test_recorded_notes_read_back_whole(self):
        COMPARE.record_answers(NOTES_STEP, {self.set_path: NOTES})
        self.assertEqual(COMPARE.own_answer(NOTES_STEP, self.set_path), NOTES)
        self.assertFalse(self.holds(NOTES_STEP, OTHER_NOTES))

    def test_a_checksum_holds_only_the_answer_it_was_taken_of(self):
        COMPARE.record_answers(CHECKSUM_STEP, {self.set_path: NOTES})
        self.assertTrue(self.holds(CHECKSUM_STEP, NOTES))
        self.assertFalse(self.holds(CHECKSUM_STEP, OTHER_NOTES))

    def test_a_saved_set_is_held_to_the_set_file_whatever_its_formatting(self):
        COMPARE.record_answers(SET_STEP, {self.set_path: SET_TEXT})
        self.assertEqual(stored_answers.read_checksums(COMPARE.OWN_ANSWERS), {COMPARE.key_of(self.set_path): {}})
        self.assertTrue(self.holds(SET_STEP, SET_TEXT))
        self.assertTrue(self.holds(SET_STEP, SET_REFORMATTED))
        self.assertFalse(self.holds(SET_STEP, OTHER_SET))

    def test_a_saved_set_that_differs_from_its_file_is_held_by_its_checksum(self):
        COMPARE.record_answers(SET_STEP, {self.set_path: OTHER_SET})
        self.assertTrue(self.holds(SET_STEP, OTHER_SET))
        self.assertFalse(self.holds(SET_STEP, SET_TEXT))

    def test_recording_one_step_keeps_the_others(self):
        COMPARE.record_answers(CHECKSUM_STEP, {self.set_path: NOTES})
        COMPARE.record_answers(NOTES_STEP, {self.set_path: OTHER_NOTES})
        self.assertTrue(self.holds(CHECKSUM_STEP, NOTES))
        self.assertTrue(self.holds(NOTES_STEP, OTHER_NOTES))


if __name__ == "__main__":
    unittest.main()
