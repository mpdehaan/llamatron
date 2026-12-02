# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

"""Storing the comparisons' approved answers, a folder a set, a file a step inside it.

An answer is the text a comparison step prints for a set. A set's folder is named for the set, such as
examples/learning/08_tie for examples/learning/08_tie.yml, and holds one file a step, named for the step, beside an
index saying which set each answer was approved for. An answer is stored in the smallest way that still holds it:

- Where a step's answer is the set's own text, as saving a set already in the current layout must give, nothing is
  stored: the set itself is the answer, so the answer cannot drift from it.
- A step whose answer is large and follows from the played song, which the render step holds in full, stores the
  answer's fingerprint alone. A changed answer is caught; which line changed is found by making the answer again from
  the last commit.
- Every other answer is stored as plain text that git diffs line by line: text that is lines already as it is, and
  text that is JSON as indented JSON, a value to a line, beside whether its letters were escaped, so that it reads back
  as the same text. An answer that does not read back exactly is stored whole as text instead.
"""

import hashlib
import json

# The kinds of file an answer is stored in, and each set's index of its answers.
TEXT_SUFFIX = '.txt'
JSON_SUFFIX = '.json'
FINGERPRINT_SUFFIX = '.sha512'
ANSWER_SUFFIXES = (TEXT_SUFFIX, JSON_SUFFIX, FINGERPRINT_SUFFIX)
INDEX = 'index.json'
# A set file's suffix, which its folder of answers is named without.
SET_SUFFIX = '.yml'
# The steps whose answer is the set's own text where the set is saved in the current layout.
SET_STEPS = ('layout', 'migrate', 'save')
# The steps whose answers are stored as fingerprints.
FINGERPRINT_STEPS = ('edits', 'import', 'pattern_edits', 'player', 'timeline')
# The fields of an index's entry for a step: the hash of the set the answer was approved for, and how it is stored.
SET_HASH = 'set'
STORED = 'stored'
THE_SET_ITSELF = 'the set itself'
A_FILE = 'a file'
# The fields of a stored JSON answer.
ESCAPED = 'escaped'
ANSWER = 'answer'
# How deep the stored JSON is indented at each level.
INDENT = 1
ENCODING = 'utf-8'
LINE_END = '\n'


class Fingerprint:
    """An approved answer held by its fingerprint alone."""

    def __init__(self, digest):
        self.digest = digest

    def matches(self, answer):
        """Return whether an answer is the one the fingerprint was taken of."""
        return fingerprint_of(answer) == self.digest


def fingerprint_of(answer):
    """Return an answer's fingerprint."""
    return hashlib.sha512(answer.encode(ENCODING)).hexdigest()


def set_folder(root, key):
    """Return the folder of a set's answers under a root, from the set's place as the answers name it."""
    place = root / key
    return place.with_suffix('') if place.suffix == SET_SUFFIX else place


def set_as_answer(key, set_bytes):
    """Return a set's own text as a step prints it, without its last line end, or None for a file that is no set."""
    if not key.endswith(SET_SUFFIX):
        return None
    return set_bytes.decode(ENCODING).removesuffix(LINE_END)


def read_index(folder):
    """Return a set's index of its answers, empty where it has none."""
    path = folder / INDEX
    if not path.exists():
        return {}
    return json.loads(path.read_text(encoding=ENCODING))


def record(root, key, step, set_bytes, answer):
    """Store an answer as approved for a step on a set as the set now stands, in place of the step's earlier one."""
    folder = set_folder(root, key)
    folder.mkdir(parents=True, exist_ok=True)
    for suffix in ANSWER_SUFFIXES:
        (folder / (step + suffix)).unlink(missing_ok=True)
    stored = A_FILE
    if step in SET_STEPS and answer == set_as_answer(key, set_bytes):
        stored = THE_SET_ITSELF
    elif step in FINGERPRINT_STEPS:
        (folder / (step + FINGERPRINT_SUFFIX)).write_text(fingerprint_of(answer) + LINE_END, encoding=ENCODING)
    else:
        write_answer(folder / step, answer)
    index = read_index(folder)
    index[step] = {SET_HASH: hashlib.sha256(set_bytes).hexdigest(), STORED: stored}
    (folder / INDEX).write_text(json.dumps(dict(sorted(index.items())), indent=INDENT) + LINE_END, encoding=ENCODING)


def approved(root, key, step, set_bytes):
    """Return the answer approved for a step on a set as the set now stands: its text, or its Fingerprint where that
    alone is stored, or None where none was approved for the set as it is."""
    folder = set_folder(root, key)
    entry = read_index(folder).get(step)
    if entry is None or entry[SET_HASH] != hashlib.sha256(set_bytes).hexdigest():
        return None
    if entry[STORED] == THE_SET_ITSELF:
        return set_as_answer(key, set_bytes)
    fingerprint = folder / (step + FINGERPRINT_SUFFIX)
    if fingerprint.exists():
        return Fingerprint(fingerprint.read_text(encoding=ENCODING).strip())
    return read_answer(folder / step)


def write_answer(place, text):
    """Store an answer at a place, a path without its suffix, as text or JSON, removing the other kind's file."""
    stored = stored_json(text)
    kept, other = (place.with_name(place.name + JSON_SUFFIX), place.with_name(place.name + TEXT_SUFFIX))
    if stored is None:
        kept, other = other, kept
        content = text
    else:
        content = readable(stored, 0) + LINE_END
    kept.parent.mkdir(parents=True, exist_ok=True)
    kept.write_text(content, encoding=ENCODING)
    other.unlink(missing_ok=True)


def readable(value, depth):
    """Return a value as JSON a line per item, so that git diffs it item by item, with a list of plain values, such as a
    note's fields, kept to one line."""
    inner = ' ' * (INDENT * (depth + 1))
    if isinstance(value, dict) and value:
        items = [inner + json.dumps(key, ensure_ascii=False) + ': ' + readable(item, depth + 1) for key, item in value.items()]
        return '{\n' + ',\n'.join(items) + '\n' + ' ' * (INDENT * depth) + '}'
    is_plain = all(not isinstance(item, (dict, list)) for item in value) if isinstance(value, list) else True
    if isinstance(value, list) and value and not is_plain:
        items = [inner + readable(item, depth + 1) for item in value]
        return '[\n' + ',\n'.join(items) + '\n' + ' ' * (INDENT * depth) + ']'
    return json.dumps(value, ensure_ascii=False)


def read_answer(place):
    """Return the answer stored at a place, a path without its suffix, as the text llamatron-compare wrote, or None
    where none is stored."""
    as_json = place.with_name(place.name + JSON_SUFFIX)
    if as_json.exists():
        return text_of(json.loads(as_json.read_text(encoding=ENCODING)))
    as_text = place.with_name(place.name + TEXT_SUFFIX)
    if as_text.exists():
        return as_text.read_text(encoding=ENCODING)
    return None


def stored_json(text):
    """Return the JSON to store for an answer, or None where the answer is not JSON that reads back as the same text."""
    try:
        value = json.loads(text)
    except ValueError:
        return None
    escaped = json.dumps(value) == text
    if not escaped and json.dumps(value, ensure_ascii=False) != text:
        return None
    stored = {ESCAPED: escaped, ANSWER: value}
    if text_of(stored) != text:
        return None
    return stored


def text_of(stored):
    """Return the text a stored JSON answer stands for."""
    return json.dumps(stored[ANSWER], ensure_ascii=stored[ESCAPED])
