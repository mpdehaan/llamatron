// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a step's chord rows take: chord symbols, doublings, omissions, bass notes and tensions.

pub struct ChordSymbol;

impl ChordSymbol {
    pub const MAJOR: &'static str = "M";
    pub const MINOR: &'static str = "m";
    pub const OCTAVE: &'static str = "+P8";
    pub const MINOR_THIRD: &'static str = "+m3";
    pub const MAJOR_THIRD: &'static str = "+M3";
    pub const FOURTH: &'static str = "+P4";
    pub const MINOR_SIXTH: &'static str = "+m6";
    pub const MAJOR_SIXTH: &'static str = "+M6";
    pub const DIMINISHED: &'static str = "dim";
    pub const AUGMENTED: &'static str = "aug";
    pub const SUS2: &'static str = "sus2";
    pub const SUS4: &'static str = "sus4";
    pub const POWER: &'static str = "pow";
    pub const MAJOR6: &'static str = "M6";
    pub const MINOR6: &'static str = "m6";
    pub const DOMINANT7: &'static str = "dom7";
    pub const MAJOR7: &'static str = "M7";
    pub const MINOR7: &'static str = "m7";
    pub const MINOR_MAJOR7: &'static str = "mM7";
    pub const DIMINISHED7: &'static str = "dim7";
    pub const HALF_DIMINISHED7: &'static str = "m7b5";
    pub const AUGMENTED7: &'static str = "aug7";
    pub const AUGMENTED_MAJOR7: &'static str = "augM7";
    pub const DOMINANT7_SUS4: &'static str = "7sus4";
    pub const DOMINANT9: &'static str = "dom9";
    pub const MAJOR9: &'static str = "M9";
    pub const MINOR9: &'static str = "m9";
    pub const ADD9: &'static str = "add9";
    pub const MINOR_ADD9: &'static str = "madd9";
    pub const DOMINANT11: &'static str = "dom11";
    pub const MAJOR11: &'static str = "M11";
    pub const MINOR11: &'static str = "m11";
    pub const DOMINANT13: &'static str = "dom13";
    pub const MAJOR13: &'static str = "M13";
    pub const MINOR13: &'static str = "m13";
    pub(crate) const SCALE_FIFTH: &'static str = "5";
    pub const SCALE_TRIAD: &'static str = "3";
    pub(crate) const SCALE_SEVENTH: &'static str = "7";
    pub(crate) const SCALE_NINTH: &'static str = "9";
    pub(crate) const SCALE_ELEVENTH: &'static str = "11";
    pub(crate) const SCALE_THIRTEENTH: &'static str = "13";
}

pub static INTERVAL_CHORDS: &[&str] = &["+P8", "+m3", "+M3", "+P4", "+m6", "+M6"];

pub static PROGRESSION_CHORDS: &[&str] = &[
    "M", "m", "sus2", "sus4", "dim", "aug", "pow", "M6", "m6", "dom7", "M7", "m7", "mM7", "dim7",
    "m7b5", "aug7", "augM7", "7sus4", "add9", "madd9", "dom9", "M9", "m9", "dom11", "M11", "m11",
    "dom13", "M13", "m13",
];

pub static SCALE_CHORDS: &[(&str, &[i64])] = &[
    ("5", &[0, 4]),
    ("3", &[0, 2, 4]),
    ("7", &[0, 2, 4, 6]),
    ("9", &[0, 2, 4, 6, 8]),
    ("11", &[0, 2, 4, 6, 8, 10]),
    ("13", &[0, 2, 4, 6, 8, 10, 12]),
];

pub static CHORD_SYMBOLS: &[&str] = &[
    "M", "m", "sus2", "sus4", "dim", "aug", "pow", "M6", "m6", "dom7", "M7", "m7", "mM7", "dim7",
    "m7b5", "aug7", "augM7", "7sus4", "add9", "madd9", "dom9", "M9", "m9", "dom11", "M11", "m11",
    "dom13", "M13", "m13", "5", "3", "7", "9", "11", "13", "+P8", "+m3", "+M3", "+P4", "+m6",
    "+M6",
];

pub struct DoublingWords;

impl DoublingWords {
    pub const LOW_UP: &'static str = "low_up";
    pub const ALL_UP: &'static str = "all_up";
    pub const ALL_DOWN: &'static str = "all_down";
    pub const TOP_DOWN: &'static str = "top_down";
}

pub static DOUBLINGS: &[&str] = &["low_up", "all_up", "all_down", "top_down"];

pub struct Omission;

impl Omission {
    pub const NO_THIRD: &'static str = "no3";
    pub const NO_FIFTH: &'static str = "no5";
    pub const NO_ROOT: &'static str = "no1";
    pub const NO_THIRD_FIFTH: &'static str = "no35";
    pub const NO_ROOT_FIFTH: &'static str = "no15";
}

pub static OMISSIONS: &[&str] = &["no3", "no5", "no1", "no35", "no15"];

pub static OMITTED_ROLES: &[(&str, &[&str])] = &[
    ("no3", &["third"]),
    ("no5", &["fifth"]),
    ("no1", &["root"]),
    ("no35", &["third", "fifth"]),
    ("no15", &["root", "fifth"]),
];

pub struct BassNote;

impl BassNote {
    pub(crate) const FLAT_SECOND: &'static str = "b2";
    pub(crate) const SECOND: &'static str = "2";
    pub(crate) const SHARP_SECOND: &'static str = "#2";
    pub(crate) const FLAT_THIRD: &'static str = "b3";
    pub(crate) const THIRD: &'static str = "3";
    pub(crate) const SHARP_THIRD: &'static str = "#3";
    pub(crate) const FLAT_FOURTH: &'static str = "b4";
    pub(crate) const FOURTH: &'static str = "4";
    pub(crate) const SHARP_FOURTH: &'static str = "#4";
    pub(crate) const FLAT_FIFTH: &'static str = "b5";
    pub(crate) const FIFTH: &'static str = "5";
    pub(crate) const SHARP_FIFTH: &'static str = "#5";
    pub(crate) const FLAT_SIXTH: &'static str = "b6";
    pub(crate) const SIXTH: &'static str = "6";
    pub(crate) const SHARP_SIXTH: &'static str = "#6";
    pub(crate) const FLAT_SEVENTH: &'static str = "b7";
    pub(crate) const SEVENTH: &'static str = "7";
    pub(crate) const SHARP_SEVENTH: &'static str = "#7";
}

pub static BASS_NOTES: &[(&str, &[i64])] = &[
    ("b2", &[1, -1]),
    ("2", &[1, 0]),
    ("#2", &[1, 1]),
    ("b3", &[2, -1]),
    ("3", &[2, 0]),
    ("#3", &[2, 1]),
    ("b4", &[3, -1]),
    ("4", &[3, 0]),
    ("#4", &[3, 1]),
    ("b5", &[4, -1]),
    ("5", &[4, 0]),
    ("#5", &[4, 1]),
    ("b6", &[5, -1]),
    ("6", &[5, 0]),
    ("#6", &[5, 1]),
    ("b7", &[6, -1]),
    ("7", &[6, 0]),
    ("#7", &[6, 1]),
];

pub struct Tension;

impl Tension {
    pub const FLAT_NINTH: &'static str = "b9";
    pub(crate) const NINTH: &'static str = "9";
    pub(crate) const SHARP_NINTH: &'static str = "#9";
    pub(crate) const ELEVENTH: &'static str = "11";
    pub(crate) const SHARP_ELEVENTH: &'static str = "#11";
    pub(crate) const FLAT_THIRTEENTH: &'static str = "b13";
    pub(crate) const THIRTEENTH: &'static str = "13";
}

pub static TENSIONS: &[(&str, i64)] =
    &[("b9", 13), ("9", 14), ("#9", 15), ("11", 17), ("#11", 18), ("b13", 20), ("13", 21)];
