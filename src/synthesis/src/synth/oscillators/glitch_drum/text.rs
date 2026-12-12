// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Glitch1.

use crate::constants::spec;

pub(crate) const MSG_GLITCH_DRUM_NAME: &str = "Glitch1 (Voice)";
pub(crate) const MSG_TONE_HEADING: &str = "TONE";
pub(crate) const MSG_HIT_HEADING: &str = "HIT";
pub(crate) const MSG_MODE: &str = "Mode";
/// The Modes and the Sources, beside the words the file writes.
pub(crate) static MSG_MODE_NAMES: &[(&str, &str)] =
    &[(spec::BENT, "Bent"), (spec::METAL, "Metal"), (spec::NORMAL, "Normal")];
pub(crate) const MSG_SOURCE: &str = "Source";
pub(crate) static MSG_SOURCE_NAMES: &[(&str, &str)] = &[
    (spec::WAVES, "Waves"),
    (spec::PULSES, "Pulses"),
    (spec::BITS, "Bits"),
    (spec::FOLDS, "Folds"),
];
pub(crate) const MSG_HARMONICS: &str = "Harmonics";
pub(crate) const MSG_SPREAD: &str = "Spread";
pub(crate) const MSG_MORPH: &str = "Morph";
pub(crate) const MSG_FOLD: &str = "Fold";
pub(crate) const MSG_ATTACK: &str = "Attack";
pub(crate) const MSG_NOISE: &str = "{number}% noise";
pub(crate) const MSG_POP: &str = "{number}% pop";
pub(crate) const MSG_SLOW: &str = "{number}% slow";
pub(crate) const MSG_HOLD: &str = "Hold";
pub(crate) const MSG_DECAY: &str = "Decay";
pub(crate) const MSG_CURVE: &str = "Curve";
pub(crate) const MSG_BEND: &str = "Bend";
pub(crate) const MSG_SEMITONES: &str = "{number} st";
pub(crate) const MSG_BEND_TIME: &str = "Bend time";
/// What the type offers the Mod Matrix to move, as its Moves picker names it.
pub(crate) const MSG_HARMONICS_OFFER: &str = "Osc / Harmonics";
pub(crate) const MSG_MORPH_OFFER: &str = "Osc / Morph";
pub(crate) const MSG_FOLD_OFFER: &str = "Osc / Fold";
pub(crate) const MSG_ATTACK_OFFER: &str = "Osc / Attack";
pub(crate) const MSG_HOLD_OFFER: &str = "Osc / Hold";
pub(crate) const MSG_DECAY_OFFER: &str = "Osc / Decay";
pub(crate) const MSG_CURVE_OFFER: &str = "Osc / Curve";
pub(crate) const MSG_BEND_OFFER: &str = "Osc / Bend";
pub(crate) const MSG_BEND_TIME_OFFER: &str = "Osc / Bend time";
