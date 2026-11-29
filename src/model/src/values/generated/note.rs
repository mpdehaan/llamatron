// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub struct NoteName;

impl NoteName {
    pub const C_FLAT: &'static str = "Cb";
    pub const C: &'static str = "C";
    pub const C_SHARP: &'static str = "C#";
    pub const D_FLAT: &'static str = "Db";
    pub const D: &'static str = "D";
    pub const D_SHARP: &'static str = "D#";
    pub const E_FLAT: &'static str = "Eb";
    pub const E: &'static str = "E";
    pub const E_SHARP: &'static str = "E#";
    pub const F_FLAT: &'static str = "Fb";
    pub const F: &'static str = "F";
    pub const F_SHARP: &'static str = "F#";
    pub const G_FLAT: &'static str = "Gb";
    pub const G: &'static str = "G";
    pub const G_SHARP: &'static str = "G#";
    pub const A_FLAT: &'static str = "Ab";
    pub const A: &'static str = "A";
    pub const A_SHARP: &'static str = "A#";
    pub const B_FLAT: &'static str = "Bb";
    pub const B: &'static str = "B";
    pub const B_SHARP: &'static str = "B#";
}

pub static SEMITONES_ABOVE_C: &[(&str, i64)] = &[("B#", 12), ("C", 0), ("Cb", -1), ("C#", 1), ("Db", 1), ("D", 2), ("D#", 3), ("Eb", 3), ("E", 4), ("Fb", 4), ("E#", 5), ("F", 5), ("F#", 6), ("Gb", 6), ("G", 7), ("G#", 8), ("Ab", 8), ("A", 9), ("A#", 10), ("Bb", 10), ("B", 11)];
pub static NOTE_NAMES: &[&str] = &["B#", "C", "Cb", "C#", "Db", "D", "D#", "Eb", "E", "Fb", "E#", "F", "F#", "Gb", "G", "G#", "Ab", "A", "A#", "Bb", "B"];
pub static KNOWN_NOTE_NAMES: &[&str] = &["A#", "A", "Ab", "B#", "B", "Bb", "C#", "C", "Cb", "D#", "D", "Db", "E#", "E", "Eb", "F#", "F", "Fb", "G#", "G", "Gb"];
pub static SHARP_NAMES: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
pub static FLAT_NAMES: &[&str] = &["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
pub static ROOT_NAMES: &[&str] = &["C", "C#", "Db", "D", "D#", "Eb", "E", "F", "F#", "Gb", "G", "G#", "Ab", "A", "A#", "Bb", "B"];
pub const MIN_OCTAVE: i64 = 0;
pub const MAX_OCTAVE: i64 = 10;
pub const FIRST_DEGREE: i64 = 1;
pub const FLAT_SIGN: &str = "b";
pub const NO_LENGTH: i64 = 0;
