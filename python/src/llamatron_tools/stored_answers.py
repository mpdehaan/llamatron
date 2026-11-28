# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

"""Storing the comparisons' answers as plain text that git diffs line by line, reading each back as exactly the text
llamatron-compare wrote.

An answer is the text a comparison step prints for a set. Text that is lines already, such as a render's notes or a
saved set, is stored as it is. Text that is JSON is stored as indented JSON, a value to a line, beside whether its
letters were escaped, so that it reads back as the same text. A step that prints a list of edits, each with the whole
set after it, stores the first edit's set once and every other edit's set as only what differs from it, which keeps a
set of thirty edits from being stored thirty times. Every answer is read back as it is written, and an answer that does
not read back exactly is stored whole as text instead.
"""

import copy
import json

# The two kinds of file an answer is stored in.
TEXT_SUFFIX = '.txt'
JSON_SUFFIX = '.json'
# The fields of a stored JSON answer.
ESCAPED = 'escaped'
ANSWER = 'answer'
FIRST_SET = 'first_set'
EDITS = 'edits'
# What each difference does: replace the value at a place, or put a mapping's keys in a new order, keeping the values
# of the keys it had and leaving new keys to the differences after it.
REPLACE = 'replace'
REORDER = 'reorder'
# An edit is printed as its kind, its section, its object's name and the set after it.
EDIT_FIELDS = 4
SET_FIELD = 3
# How deep the stored JSON is indented at each level.
INDENT = 1
ENCODING = 'utf-8'


def write_answer(place, text):
    """Store an answer at a place, a path without its suffix, as text or JSON, removing the other kind's file."""
    stored = stored_json(text)
    kept, other = (place.with_name(place.name + JSON_SUFFIX), place.with_name(place.name + TEXT_SUFFIX))
    if stored is None:
        kept, other = other, kept
        content = text
    else:
        content = readable(stored, 0) + '\n'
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
    if is_list_of_edits(value):
        stored = {ESCAPED: escaped, FIRST_SET: value[0][SET_FIELD], EDITS: edits_by_difference(value)}
    if text_of(stored) != text:
        return None
    return stored


def text_of(stored):
    """Return the text a stored JSON answer stands for."""
    if EDITS in stored:
        value = edits_in_full(stored[FIRST_SET], stored[EDITS])
    else:
        value = stored[ANSWER]
    return json.dumps(value, ensure_ascii=stored[ESCAPED])


def is_list_of_edits(value):
    """Return whether an answer is a list of edits, each ending with the set after it."""
    if not isinstance(value, list) or not value:
        return False
    return all(isinstance(edit, list) and len(edit) == EDIT_FIELDS and isinstance(edit[SET_FIELD], dict) for edit in value)


def edits_by_difference(edits):
    """Return a list of edits with each set replaced by what differs from the first edit's set."""
    first = edits[0][SET_FIELD]
    return [edit[:SET_FIELD] + [differences(first, edit[SET_FIELD], [])] for edit in edits]


def edits_in_full(first, edits):
    """Return a list of edits with each set rebuilt from the first edit's set and what differs from it."""
    return [edit[:SET_FIELD] + [with_differences(first, edit[SET_FIELD])] for edit in edits]


def differences(before, after, place):
    """Return what differs between two values, as a list of differences, each a replaced value at a place or a
    mapping's keys in a new order. A mapping is followed key by key, its new order recorded first where its keys
    changed, and a list is followed where it is as long, so that a value rebuilt from the differences has every key in
    its order."""
    if isinstance(before, dict) and isinstance(after, dict):
        found = []
        if list(before) != list(after):
            found.append([REORDER, place, list(after)])
        for key in after:
            if key in before:
                found += differences(before[key], after[key], place + [key])
            else:
                found.append([REPLACE, place + [key], after[key]])
        return found
    if isinstance(before, list) and isinstance(after, list) and len(before) == len(after):
        found = []
        for index, (one, other) in enumerate(zip(before, after)):
            found += differences(one, other, place + [index])
        return found
    # A list not followed above differs in its length, and is stored whole.
    is_container = isinstance(after, (dict, list))
    if not is_container and type(before) is type(after) and before == after:
        return []
    return [[REPLACE, place, after]]


def with_differences(first, found):
    """Return a copy of a value with the differences applied in order."""
    holder = {ANSWER: copy.deepcopy(first)}
    for kind, place, value in found:
        parent, key = holder, ANSWER
        for step in place:
            parent, key = parent[key], step
        if kind == REORDER:
            kept = parent[key]
            parent[key] = {name: kept.get(name) for name in value}
        else:
            parent[key] = value
    return holder[ANSWER]
