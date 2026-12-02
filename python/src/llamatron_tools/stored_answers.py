# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

"""Storing the comparisons' approved answers: one file of checksums for every set, and each set's notes beside it.

An answer is the text a comparison step prints for a set. Under the answers' folder:

- `checksums.json` names each set by its place, such as examples/learning/08_tie.yml, and holds one checksum for each
  step approved for it. A changed answer is caught; which line changed is found by making the answer again from the
  last commit.
- A set's rendered notes are stored whole, as text that git diffs line by line, in a file named for the set, such as
  examples/learning/08_tie.txt, since a change to the notes is the one a person reads to judge it.
- Where a step's answer is the set's own text, as saving a set that llamatron wrote must give, nothing is stored: the
  set itself is the answer, so the answer cannot drift from it.
"""

import hashlib
import json

CHECKSUMS = 'checksums.json'
# The suffix of a set's file of notes, and a set file's suffix, which it takes the place of.
NOTES_SUFFIX = '.txt'
SET_SUFFIX = '.yml'
# The step whose answer is stored whole, and the steps whose answer is the set's own text where the set is written as
# llamatron saves it.
NOTES_STEP = 'render'
SET_STEPS = ('layout', 'migrate', 'save')
# How deep the stored JSON is indented at each level.
INDENT = 1
ENCODING = 'utf-8'
LINE_END = '\n'


class Fingerprint:
    """An approved answer held by its checksum alone."""

    def __init__(self, digest):
        self.digest = digest

    def matches(self, answer):
        """Return whether an answer is the one the checksum was taken of."""
        return fingerprint_of(answer) == self.digest


def fingerprint_of(answer):
    """Return an answer's checksum."""
    return hashlib.sha512(answer.encode(ENCODING)).hexdigest()


def notes_path(root, key):
    """Return where a set's notes are stored under a root, from the set's place as the answers name it."""
    place = root / key
    return place.with_suffix(NOTES_SUFFIX) if place.suffix == SET_SUFFIX else place.with_name(place.name + NOTES_SUFFIX)


def set_as_answer(key, set_bytes):
    """Return a set's own text as a step prints it, without its last line end, or None for a file that is no set."""
    if not key.endswith(SET_SUFFIX):
        return None
    return set_bytes.decode(ENCODING).removesuffix(LINE_END)


def read_checksums(root):
    """Return every set's checksums by step, empty where none are stored."""
    path = root / CHECKSUMS
    if not path.exists():
        return {}
    return json.loads(path.read_text(encoding=ENCODING))


def write_checksums(root, checksums):
    """Store every set's checksums, the sets and each set's steps in order, so that a change is a line of its own."""
    root.mkdir(parents=True, exist_ok=True)
    ordered = {key: dict(sorted(steps.items())) for key, steps in sorted(checksums.items())}
    (root / CHECKSUMS).write_text(json.dumps(ordered, indent=INDENT) + LINE_END, encoding=ENCODING)


def record(root, answers, step):
    """Store answers as approved for a step, each for the set it is given beside, as (key, set_bytes, answer), in
    place of the step's earlier answer for that set."""
    checksums = read_checksums(root)
    for key, set_bytes, answer in answers:
        steps = checksums.setdefault(key, {})
        steps.pop(step, None)
        if step == NOTES_STEP:
            path = notes_path(root, key)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(answer + LINE_END, encoding=ENCODING)
        elif step not in SET_STEPS or answer != set_as_answer(key, set_bytes):
            steps[step] = fingerprint_of(answer)
    write_checksums(root, checksums)


def approved(root, key, step, set_bytes):
    """Return the answer approved for a step on a set: its text, or its Fingerprint where a checksum alone is stored,
    or None where no answer of any step was approved for the set."""
    steps = read_checksums(root).get(key)
    if steps is None:
        return None
    if step == NOTES_STEP:
        path = notes_path(root, key)
        return path.read_text(encoding=ENCODING).removesuffix(LINE_END) if path.exists() else None
    if step in steps:
        return Fingerprint(steps[step])
    if step in SET_STEPS:
        return set_as_answer(key, set_bytes)
    return None
