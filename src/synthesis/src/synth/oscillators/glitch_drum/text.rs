// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Glitch1.

use crate::constants::spec;

pub const MSG_GLITCH_DRUM_NAME: &str = "Glitch1 (Voice)";
pub const MSG_TONE_HEADING: &str = "TONE";
pub const MSG_HIT_HEADING: &str = "HIT";
pub const MSG_MODE: &str = "Mode";
/// The Modes and the Sources, beside the words the file writes.
pub static MSG_MODE_NAMES: &[(&str, &str)] =
    &[(spec::BENT, "Bent"), (spec::METAL, "Metal"), (spec::NORMAL, "Normal")];
pub const MSG_SOURCE: &str = "Source";
pub static MSG_SOURCE_NAMES: &[(&str, &str)] = &[
    (spec::WAVES, "Waves"),
    (spec::PULSES, "Pulses"),
    (spec::BITS, "Bits"),
    (spec::FOLDS, "Folds"),
];
pub const MSG_HARMONICS: &str = "Harmonics";
pub const MSG_SPREAD: &str = "Spread";
pub const MSG_MORPH: &str = "Morph";
pub const MSG_FOLD: &str = "Fold";
pub const MSG_ATTACK: &str = "Attack";
pub const MSG_NOISE: &str = "{number}% noise";
pub const MSG_POP: &str = "{number}% pop";
pub const MSG_SLOW: &str = "{number}% slow";
pub const MSG_HOLD: &str = "Hold";
pub const MSG_DECAY: &str = "Decay";
pub const MSG_CURVE: &str = "Curve";
pub const MSG_BEND: &str = "Bend";
pub const MSG_SEMITONES: &str = "{number} st";
pub const MSG_BEND_TIME: &str = "Bend time";
