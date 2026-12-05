// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the Pitch Shifter shows: its name, its labels, the short labels its tab shows beside them, its columns'
//! headings and the names of its choices.

use llamatron_names::{divisions, frequency_words as words, spec};

use super::names;

/// The effect's name as the effect picker shows it.
pub const MSG_NAME_SHOWN: &str = "Pitch Shifter";

pub const MSG_MODE_LABEL: &str = "FX {number} mode";
pub const MSG_PITCH_LABEL: &str = "FX {number} pitch";
pub const MSG_STEPS_LABEL: &str = "FX {number} steps";
pub const MSG_SWARM_LABEL: &str = "FX {number} swarm";
pub const MSG_CHORD_LABEL: &str = "FX {number} chord";
pub const MSG_GRAIN_RATE_LABEL: &str = "FX {number} grain rate";
pub const MSG_GRIT_LABEL: &str = "FX {number} grit";
pub const MSG_CLIMB_LABEL: &str = "FX {number} climb";
pub const MSG_SIZE_LABEL: &str = "FX {number} size";
pub const MSG_VOWEL_LABEL: &str = "FX {number} vowel";
pub const MSG_CARRIER_LABEL: &str = "FX {number} carrier";
pub const MSG_HOLD_LABEL: &str = "FX {number} hold";

/// The short labels the tab shows beside each setting.
pub const MSG_MODE_SHOWN: &str = "Mode";
pub const MSG_PITCH_SHOWN: &str = "Pitch";
pub const MSG_STEPS_SHOWN: &str = "Steps";
pub const MSG_SWARM_SHOWN: &str = "Swarm";
pub const MSG_CHORD_SHOWN: &str = "Chord";
pub const MSG_GRAIN_RATE_SHOWN: &str = "Grain rate";
pub const MSG_GRIT_SHOWN: &str = "Grit";
pub const MSG_CLIMB_SHOWN: &str = "Climb";
pub const MSG_SIZE_SHOWN: &str = "Size";
pub const MSG_VOWEL_SHOWN: &str = "Vowel";
pub const MSG_CARRIER_SHOWN: &str = "Carrier";
pub const MSG_HOLD_SHOWN: &str = "Hold";

/// The headings of each mode's own column.
pub const MSG_GRANULATE_HEADING: &str = "GRANULATE";
pub const MSG_VOCALIZE_HEADING: &str = "VOCALIZE";
pub const MSG_DIGITIZE_HEADING: &str = "DIGITIZE";

/// How Pitch in semitones and Size show their number.
pub const MSG_SEMITONES_SHOWN: &str = "{number:+} st";

pub static MSG_MODE_NAMES: &[(&str, &str)] = &[
    (names::GRANULATE, "Granulate"),
    (names::VOCALIZE, "Vocalize"),
    (names::DIGITIZE, "Digitize"),
];
pub static MSG_STEPS_NAMES: &[(&str, &str)] = &[
    (names::SCALE_STEPS, "scale steps"),
    (names::SEMITONES, "semitones"),
];
pub static MSG_CHORD_NAMES: &[(&str, &str)] = &[
    (spec::OFF, "off"),
    (names::THIRD, "3rd"),
    (names::FIFTH, "5th"),
    (names::THIRD_AND_FIFTH, "3rd and 5th"),
    (names::SEVENTH_CHORD, "3rd 5th and 7th"),
];
pub static MSG_GRAIN_RATE_NAMES: &[(&str, &str)] = &[
    (words::HZ_8, "8 Hz"),
    (words::HZ_12, "12 Hz"),
    (words::HZ_16, "16 Hz"),
    (words::HZ_25, "25 Hz"),
    (words::HZ_35, "35 Hz"),
    (words::HZ_50, "50 Hz"),
    (words::HZ_75, "75 Hz"),
    (words::HZ_100, "100 Hz"),
    (words::HZ_150, "150 Hz"),
    (divisions::THIRTY_SECOND, "1/32"),
    (divisions::SIXTEENTH, "1/16"),
    (divisions::SIXTEENTH_TRIPLET, "1/16t"),
    (divisions::EIGHTH, "1/8"),
    (divisions::EIGHTH_TRIPLET, "1/8t"),
    (divisions::QUARTER, "1/4"),
    (names::HALF_NOTE, "×½ note"),
    (names::WHOLE_NOTE, "×1 note"),
    (names::DOUBLE_NOTE, "×2 note"),
];
pub static MSG_CARRIER_NAMES: &[(&str, &str)] = &[
    (spec::SAW, "saw"),
    (spec::PULSE, "pulse"),
    (spec::NOISE, "noise"),
];

/// How Vowel shows where it stands: on a vowel, or between two.
pub const MSG_VOWEL_A: &str = "A";
pub const MSG_VOWEL_A_E: &str = "A–E";
pub const MSG_VOWEL_E: &str = "E";
pub const MSG_VOWEL_E_I: &str = "E–I";
pub const MSG_VOWEL_I: &str = "I";
pub const MSG_VOWEL_I_O: &str = "I–O";
pub const MSG_VOWEL_O: &str = "O";
pub const MSG_VOWEL_O_U: &str = "O–U";
pub const MSG_VOWEL_U: &str = "U";
