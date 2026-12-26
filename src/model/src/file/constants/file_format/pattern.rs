// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern: its settings, its rows, and the values a step's cell takes.

use llamatron_math::Rational;

pub struct PatternWords;

impl PatternWords {
    pub const STEPS: &'static str = "steps";
    pub const STEP_SIZE: &'static str = "step_size";
    pub const TIME_SIGNATURE: &'static str = "time_signature";
    pub const GROUPING: &'static str = "grouping";
    pub const ENTRY_SIZE: &'static str = "entry_size";
    pub const VOICES: &'static str = "voices";
    pub const DIRECTION: &'static str = "direction";
    pub const GROUP: &'static str = "group";
    pub const WORDS: &'static str = "words";
    /// The scale length a pattern was written for, which files saved before 1.1.24 may carry and only their migration
    /// reads.
    pub const SCALE_LENGTH: &'static str = "scale_length";
}

pub struct PatternRowWords;

impl PatternRowWords {
    pub const DEGREE: &'static str = "degree";
    pub const GATE: &'static str = "gate";
    pub const DOT: &'static str = "dot";
    pub const ACCIDENTAL: &'static str = "accidental";
    pub const OCTAVE: &'static str = "octave";
    pub const CHORD: &'static str = "chord";
    pub const INVERSION: &'static str = "inversion";
    pub const DOUBLE: &'static str = "double";
    pub const OMIT: &'static str = "omit";
    pub const BASS: &'static str = "bass";
    pub const BASS_OCTAVE: &'static str = "bass_octave";
    pub const TENSION: &'static str = "tension";
    pub const CHORD_SCALE: &'static str = "chord_scale";
    pub const VELOCITY: &'static str = "velocity";
    pub const ACCENT: &'static str = "accent";
    pub const PROBABILITY: &'static str = "probability";
    pub const GLIDE: &'static str = "glide";
    pub const TIE: &'static str = "tie";
    pub const RATCHET: &'static str = "ratchet";
    pub const RATCHET_OFFSET: &'static str = "ratchet_offset";
    pub const GRAB: &'static str = "grab";
    pub const KEYSWITCH: &'static str = "keyswitch";
    pub const CC1: &'static str = "cc1";
    pub const CC2: &'static str = "cc2";
    pub const CC3: &'static str = "cc3";
    pub const CC4: &'static str = "cc4";
    pub const SLIDE: &'static str = "slide";
    pub(crate) const AD_NOTE: &'static str = "ad_note";
    pub(crate) const BD_NOTE: &'static str = "bd_note";
    pub(crate) const CD_NOTE: &'static str = "cd_note";
    pub(crate) const DD_NOTE: &'static str = "dd_note";
    pub(crate) const ED_NOTE: &'static str = "ed_note";
    pub(crate) const FD_NOTE: &'static str = "fd_note";
    pub(crate) const GD_NOTE: &'static str = "gd_note";
    pub(crate) const HD_NOTE: &'static str = "hd_note";
    pub(crate) const AD_VELOCITY: &'static str = "ad_velocity";
    pub(crate) const BD_VELOCITY: &'static str = "bd_velocity";
    pub(crate) const CD_VELOCITY: &'static str = "cd_velocity";
    pub(crate) const DD_VELOCITY: &'static str = "dd_velocity";
    pub(crate) const ED_VELOCITY: &'static str = "ed_velocity";
    pub(crate) const FD_VELOCITY: &'static str = "fd_velocity";
    pub(crate) const GD_VELOCITY: &'static str = "gd_velocity";
    pub(crate) const HD_VELOCITY: &'static str = "hd_velocity";
    pub(crate) const AD_RESET: &'static str = "ad_reset";
    pub(crate) const BD_RESET: &'static str = "bd_reset";
    pub(crate) const CD_RESET: &'static str = "cd_reset";
    pub(crate) const DD_RESET: &'static str = "dd_reset";
    pub(crate) const ED_RESET: &'static str = "ed_reset";
    pub(crate) const FD_RESET: &'static str = "fd_reset";
    pub(crate) const GD_RESET: &'static str = "gd_reset";
    pub(crate) const HD_RESET: &'static str = "hd_reset";
    pub const STOP_C1: &'static str = "stop_c1";
    pub(crate) const STOP_C2: &'static str = "stop_c2";
    pub(crate) const STOP_C3: &'static str = "stop_c3";
    pub(crate) const STOP_C4: &'static str = "stop_c4";
    pub(crate) const STOP_C5: &'static str = "stop_c5";
    pub const RESTART_C1: &'static str = "restart_c1";
    pub(crate) const RESTART_C2: &'static str = "restart_c2";
    pub(crate) const RESTART_C3: &'static str = "restart_c3";
    pub(crate) const RESTART_C4: &'static str = "restart_c4";
    pub(crate) const RESTART_C5: &'static str = "restart_c5";
    pub const MUTE_C1: &'static str = "mute_c1";
    pub const MUTE_C2: &'static str = "mute_c2";
    pub const MUTE_C3: &'static str = "mute_c3";
    pub(crate) const MUTE_C4: &'static str = "mute_c4";
    pub(crate) const MUTE_C5: &'static str = "mute_c5";
}

pub struct StepDirectionWords;

impl StepDirectionWords {
    pub const FORWARD: &'static str = "forward";
    pub const REVERSE_A: &'static str = "reverse_a";
    pub const REVERSE_B: &'static str = "reverse_b";
    pub const ALTERNATE: &'static str = "alternate";
    pub const PENDULUM: &'static str = "pendulum";
    pub const RANDOM: &'static str = "random";
    pub const BROWNIAN: &'static str = "brownian";
    pub(crate) const EITHERWAY: &'static str = "eitherway";
}

/// The lengths a step's gate is stepped through, in whole notes.
pub static GATE_LENGTH_CHOICES: &[Rational] = &[
    Rational::from_lowest_terms(1, 64),
    Rational::from_lowest_terms(1, 32),
    Rational::from_lowest_terms(1, 16),
    Rational::from_lowest_terms(1, 8),
    Rational::from_lowest_terms(1, 4),
    Rational::from_lowest_terms(1, 2),
    Rational::whole(1),
    Rational::whole(2),
    Rational::whole(4),
];

pub struct GateModifier;

impl GateModifier {
    pub const DOTTED: &'static str = "d";
    pub const TRIPLET: &'static str = "t";
}

pub struct Accidental;

impl Accidental {
    pub const SHARP: &'static str = "#";
    pub const FLAT: &'static str = "b";
}

pub static CHORD_ROWS: &[&str] =
    &["chord", "tension", "chord_scale", "inversion", "double", "omit", "bass", "bass_octave"];

pub static PITCH_ROWS: &[&str] = &[
    "degree",
    "octave",
    "accidental",
    "chord",
    "tension",
    "chord_scale",
    "inversion",
    "double",
    "omit",
    "bass",
    "bass_octave",
];

pub static PATTERN_ROWS: &[&str] = &[
    "degree",
    "gate",
    "dot",
    "accidental",
    "octave",
    "chord",
    "inversion",
    "double",
    "omit",
    "bass",
    "bass_octave",
    "tension",
    "chord_scale",
    "velocity",
    "accent",
    "probability",
    "glide",
    "tie",
    "ratchet",
    "ratchet_offset",
    "grab",
    "keyswitch",
    "cc1",
    "cc2",
    "cc3",
    "cc4",
    "slide",
    "ad_note",
    "bd_note",
    "cd_note",
    "dd_note",
    "ed_note",
    "fd_note",
    "gd_note",
    "hd_note",
    "ad_velocity",
    "bd_velocity",
    "cd_velocity",
    "dd_velocity",
    "ed_velocity",
    "fd_velocity",
    "gd_velocity",
    "hd_velocity",
    "ad_reset",
    "bd_reset",
    "cd_reset",
    "dd_reset",
    "ed_reset",
    "fd_reset",
    "gd_reset",
    "hd_reset",
    "stop_c1",
    "stop_c2",
    "stop_c3",
    "stop_c4",
    "stop_c5",
    "restart_c1",
    "restart_c2",
    "restart_c3",
    "restart_c4",
    "restart_c5",
    "mute_c1",
    "mute_c2",
    "mute_c3",
    "mute_c4",
    "mute_c5",
];

pub static CC_ROWS: &[&str] = &["cc1", "cc2", "cc3", "cc4"];

pub const NOTE_LETTERS: &str = "ABCDEFG";

pub static ACCIDENTALS: &[(&str, i64)] = &[("#", 1), ("b", -1)];
