// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words Speech reads apart from the letter rules: the pronouncing dictionary's sounds, the letters' and digits'
//! names, and the prefixes and words the stress rule passes over (`../llamatron_designs/notes/synthesis/SPEECH.md` 2.2).

/// Each sound of the CMU Pronouncing Dictionary as the dictionary writes it, with the name of the same sound here.
/// Its unstressed AH is the weak vowel ([`DICTIONARY_WEAK_VOWEL`]).
pub(in super::super) static DICTIONARY_SOUNDS: [(&str, &str); 39] = [
    ("AA", "AA"),
    ("AE", "AE"),
    ("AH", "AH"),
    ("AO", "AO"),
    ("AW", "AW"),
    ("AY", "AY"),
    ("EH", "EH"),
    ("ER", "ER"),
    ("EY", "EY"),
    ("IH", "IH"),
    ("IY", "IY"),
    ("OW", "OW"),
    ("OY", "OY"),
    ("UH", "UH"),
    ("UW", "UW"),
    ("B", "b"),
    ("CH", "CH"),
    ("D", "d"),
    ("DH", "DH"),
    ("F", "f"),
    ("G", "g"),
    ("HH", "h"),
    ("JH", "j"),
    ("K", "k"),
    ("L", "l"),
    ("M", "m"),
    ("N", "n"),
    ("NG", "NG"),
    ("P", "p"),
    ("R", "r"),
    ("S", "s"),
    ("SH", "SH"),
    ("T", "t"),
    ("TH", "TH"),
    ("V", "v"),
    ("W", "w"),
    ("Y", "y"),
    ("Z", "z"),
    ("ZH", "ZH"),
];

/// The dictionary's unstressed AH, and the name of the weak vowel it is here.
pub(in super::super) const DICTIONARY_WEAK_VOWEL: (&str, &str) = ("AH", "AX");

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

/// Each digit's word, looked up as a typed word is, one digit at a time as Wasser's PARSE.C reads a number.
pub(in super::super) static DIGIT_WORDS: [&str; 10] =
    ["ZERO", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE"];

/// The prefixes whose syllable the stress passes over in a word of more than one syllable (decision 7006).
pub(in super::super) static UNSTRESSED_PREFIXES: [&str; 10] =
    ["A", "BE", "DE", "RE", "UN", "IN", "EX", "CON", "COM", "PRO"];

/// The words of one syllable that take no stress (decision 7006).
pub(in super::super) static FUNCTION_WORDS: [&str; 14] =
    ["THE", "A", "AN", "OF", "TO", "AND", "OR", "IN", "ON", "AT", "IS", "IT", "FOR", "WITH"];
