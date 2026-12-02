# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""The comparisons hold a set changed since the freeze to llamatron's own recorded answer: an answer recorded for a set
reads back while the set stands as it was, and no longer once the set changes, so that a changed set fails until its
answer is recorded again."""

import importlib.util
import json
import pathlib
import shutil
import sys
import unittest

TOP = pathlib.Path(__file__).resolve().parent.parent.parent
TOOL = TOP / "internal_tools" / "compare_llamatron.py"
SPEC = importlib.util.spec_from_file_location("compare_llamatron", TOOL)
COMPARE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(COMPARE)
TOOLS_PACKAGE = TOP / "python" / "src"
sys.path.insert(0, str(TOOLS_PACKAGE))
from llamatron_tools import stored_answers  # noqa: E402
# A working folder of the test's own, git-ignored, and the made-up step, set and answer it records.
WORKING = TOP / ".cache" / "test_compare_answers"
STEP = "render"
# A step whose answer is the set's own text where the set is in the current layout, and one held by its fingerprint.
SET_STEP = "save"
FINGERPRINT_STEP = "player"
SET_NAME = "made_up.yml"
ANSWER = "the made-up set's notes"
# Made-up answers of each kind a step prints: lines of text, JSON with an escaped letter, and a list of edits, each
# with the set after it, where a move puts the set's patterns in a new order, an add makes one and a delete removes one.
TEXT_ANSWER = "song made_up\n0 1/16 36 94\n"
SET_BEFORE = {"title": "made up", "patterns": {"bass": [36, 38], "lead": [60, 62]}}
SET_MOVED = {"title": "made up", "patterns": {"lead": [60, 62], "bass": [36, 38]}}
SET_ADDED = {"title": "made up", "patterns": {"bass": [36, 38], "lead": [60, 62], "pad": [48]}}
SET_DELETED = {"title": "made up \u266d", "patterns": {"lead": [60, 62, 64]}}
EDIT_ANSWER = json.dumps([["rename", "scales", "B Minor", SET_BEFORE], ["move", "patterns", "bass", SET_MOVED],
                          ["add", "patterns", "pad", SET_ADDED], ["delete", "patterns", "bass", SET_DELETED]])
ESCAPED_ANSWER = json.dumps({"title": "made up \u266d"})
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

    def test_a_saved_set_that_equals_its_set_stores_no_file(self):
        COMPARE.record_answers(SET_STEP, {self.set_path: SET_NAME})
        folder = stored_answers.set_folder(WORKING / ANSWERS_FOLDER, COMPARE.key_of(self.set_path))
        self.assertEqual([path.name for path in folder.iterdir()], [stored_answers.INDEX])
        self.assertEqual(COMPARE.own_answer(SET_STEP, self.set_path), SET_NAME)

    def test_a_saved_set_that_differs_from_its_set_is_stored(self):
        COMPARE.record_answers(SET_STEP, {self.set_path: ANSWER})
        self.assertEqual(COMPARE.own_answer(SET_STEP, self.set_path), ANSWER)

    def test_a_fingerprinted_answer_holds_only_the_same_answer(self):
        COMPARE.record_answers(FINGERPRINT_STEP, {self.set_path: TEXT_ANSWER})
        held = COMPARE.own_answer(FINGERPRINT_STEP, self.set_path)
        self.assertTrue(COMPARE.same_answer(FINGERPRINT_STEP, held, TEXT_ANSWER))
        self.assertFalse(COMPARE.same_answer(FINGERPRINT_STEP, held, TEXT_ANSWER + ANSWER))

    def test_every_kind_of_answer_reads_back_as_its_text(self):
        place = WORKING / ANSWERS_FOLDER / SET_NAME
        for answer in (TEXT_ANSWER, ESCAPED_ANSWER, EDIT_ANSWER):
            stored_answers.write_answer(place, answer)
            self.assertEqual(stored_answers.read_answer(place), answer)


if __name__ == "__main__":
    unittest.main()
