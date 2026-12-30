// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names in the tests' set, and the words on its Roll, that the tests of what a piano roll shows use.

use llamatron_math::Rational;
use llamatron_strings::marks::MSG_NONE_SHOWN;

/// The tests' set's track of tunes, its bass's track with the patterns it plays in the verse and the chorus, and those
/// scenes.
pub(super) const TUNES: &str = "lead";
pub(super) const BASS: &str = "bass";
pub(super) const BASS_PATTERNS: [&str; 2] = ["bounce-2", "drive"];
pub(super) const VERSE: &str = "verse";
pub(super) const CHORUS: &str = "chorus";
/// The pattern the chords' track plays in the chorus, its steps 1/8.
pub(super) const CHORDS_PATTERN: &str = "pushes";
/// The bars the tests read, counted from 1, and that some rows are read in pairs.
pub(super) const FIRST_BAR: usize = 1;
pub(super) const SECOND_BAR: usize = 2;
pub(super) const THIRD_BAR: usize = 3;
pub(super) const PAIR: usize = 2;
/// The patterns of the tests' set that the verse's tune can be compared with, none first: every other melodic one.
pub(super) const CHOICES: [&str; 14] = [
    MSG_NONE_SHOWN,
    "bounce",
    "bounce-2",
    "bounce-3",
    "bridge tune",
    "chorus tune",
    "drive",
    "ending tune",
    "lift tune",
    CHORDS_PATTERN,
    "pushes-2",
    "stabs",
    "stabs-2",
    "stabs-3",
];
/// Letters that the name of the pattern the tests add has together, and no other pattern's.
pub(super) const SPARE_LETTERS: &str = "spa";
/// The scale one of its notes is borrowed from.
pub(super) const BORROWED_SCALE: &str = "minor";
/// The words on the overview of the chorus's tune: its bars and the chord of each.
pub(super) const OVERVIEW_WORDS: [&str; 10] =
    ["8", "bars", "G", "Eb", "F", "G", "G", "Eb", "F", "G"];
/// The words on the overview of the verse's tune.
pub(super) const VERSE_OVERVIEW_WORDS: [&str; 10] =
    ["8", "bars", "G", "G", "F", "C", "G", "G", "F", "C"];
/// The length of a chord struck in the middle of a bar that lasts to the bar's end.
pub(super) const HALF_A_BAR: Rational = Rational::from_lowest_terms(1, 2);
/// The folders the exports' tests write to.
pub(super) const CHORDS_EXPORT_FOLDER: &str = "chords_from";
pub(super) const COMPARED_EXPORT_FOLDER: &str = "compare_with";
