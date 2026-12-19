// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words Speech reads apart from the letter rules: the exceptions, the letters' and digits' names, and the
//! prefixes and words the stress rule passes over (`.claude/notes/synthesis/SPEECH.md` 2.2).

/// Whole words the letter rules say wrongly, each with the names of its sounds, looked up before the rules: the
/// misses found by running the rules over about 400 of the commonest English words and the words of songs, the
/// digits' words among them, each written as General American says it.
pub(in super::super) static EXCEPTIONS: [(&str, &str); 41] = [
    ("ABOUT", "AXbAWt"),
    ("BEAUTIFUL", "byUWtIHfAXl"),
    ("BUSINESS", "bIHznAXs"),
    ("CITY", "sIHtIY"),
    ("COLOR", "kAHlER"),
    ("COMPANY", "kAHmpAXnIY"),
    ("COUNTRY", "kAHntrIY"),
    ("DEATH", "dEHTH"),
    ("DONE", "dAHn"),
    ("EYE", "AY"),
    ("FAMILY", "fAEmAXlIY"),
    ("FRIEND", "frEHnd"),
    ("GONE", "gAOn"),
    ("HEART", "hAArt"),
    ("HEAVEN", "hEHvAXn"),
    ("HEY", "hEY"),
    ("HOUSE", "hAWs"),
    ("HUSBAND", "hAHzbAXnd"),
    ("JUST", "jAHst"),
    ("LAUGH", "lAEf"),
    ("MACHINE", "mAXSHIYn"),
    ("MAYBE", "mEYbIY"),
    ("MONEY", "mAHnIY"),
    ("NUMBER", "nAHmbER"),
    ("OCEAN", "OWSHAXn"),
    ("OH", "OW"),
    ("PEOPLE", "pIYpAXl"),
    ("RIVER", "rIHvER"),
    ("SAYS", "sEHz"),
    ("SEVEN", "sEHvAXn"),
    ("SON", "sAHn"),
    ("SOUL", "sOWl"),
    ("SUCH", "sAHCH"),
    ("TOGETHER", "tAXgEHDHER"),
    ("TOMORROW", "tAXmAArOW"),
    ("TONIGHT", "tAXnAYt"),
    ("TOUCH", "tAHCH"),
    ("VERY", "vEHrIY"),
    ("WOMAN", "wUHmAXn"),
    ("YEAH", "yAE"),
    ("ZERO", "zIYrOW"),
];

/// Each letter's name, as a letter alone on a line is read.
pub(in super::super) static LETTER_NAMES: [(char, &str); 26] = [
    ('A', "EY"),
    ('B', "bIY"),
    ('C', "sIY"),
    ('D', "dIY"),
    ('E', "IY"),
    ('F', "EHf"),
    ('G', "jIY"),
    ('H', "EYCH"),
    ('I', "AY"),
    ('J', "jEY"),
    ('K', "kEY"),
    ('L', "EHl"),
    ('M', "EHm"),
    ('N', "EHn"),
    ('O', "OW"),
    ('P', "pIY"),
    ('Q', "kyUW"),
    ('R', "AAr"),
    ('S', "EHs"),
    ('T', "tIY"),
    ('U', "yUW"),
    ('V', "vIY"),
    ('W', "dAHbAXlyUW"),
    ('X', "EHks"),
    ('Y', "wAY"),
    ('Z', "zIY"),
];

/// Each digit's word, spelled through the letter rules as Wasser's PARSE.C reads a number, one digit at a time.
pub(in super::super) static DIGIT_WORDS: [&str; 10] =
    ["ZERO", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE"];

/// The prefixes whose syllable the stress passes over in a word of more than one syllable (decision 7006).
pub(in super::super) static UNSTRESSED_PREFIXES: [&str; 10] =
    ["A", "BE", "DE", "RE", "UN", "IN", "EX", "CON", "COM", "PRO"];

/// The words of one syllable that take no stress (decision 7006).
pub(in super::super) static FUNCTION_WORDS: [&str; 14] =
    ["THE", "A", "AN", "OF", "TO", "AND", "OR", "IN", "ON", "AT", "IS", "IT", "FOR", "WITH"];
