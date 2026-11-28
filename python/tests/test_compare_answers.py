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
SET_NAME = "made_up.yml"
ANSWER = "the made-up set's notes"
# The field of a made-up set that each set holds once.
TITLE = "title"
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

    def test_every_kind_of_answer_reads_back_as_its_text(self):
        place = WORKING / ANSWERS_FOLDER / SET_NAME
        for answer in (TEXT_ANSWER, ESCAPED_ANSWER, EDIT_ANSWER):
            stored_answers.write_answer(place, answer)
            self.assertEqual(stored_answers.read_answer(place), answer)

    def test_a_list_of_edits_keeps_one_whole_set(self):
        place = WORKING / ANSWERS_FOLDER / SET_NAME
        stored_answers.write_answer(place, EDIT_ANSWER)
        stored = place.with_name(place.name + stored_answers.JSON_SUFFIX).read_text()
        self.assertEqual(stored.count(json.dumps(SET_BEFORE[TITLE])), 1)


if __name__ == "__main__":
    unittest.main()
