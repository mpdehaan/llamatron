// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Glitch1.

use crate::constants::spec;

pub(crate) const MSG_GLITCH_DRUM_NAME: &str = "Glitch1 (Voice)";
pub(crate) const MSG_TONE_HEADING: &str = "TONE";
pub(crate) const MSG_HIT_HEADING: &str = "HIT";
/// The Modes, beside the words the file writes.
pub(crate) static MSG_MODE_NAMES: &[(&str, &str)] =
    &[(spec::BENT, "Bent"), (spec::METAL, "Metal"), (spec::NORMAL, "Normal"), (spec::ROLL, "Roll")];
/// The Wave gauge, and what it shows in each part of its sweep.
pub(crate) const MSG_WAVE: &str = "Wave";
pub(crate) const MSG_WAVES: &str = "{number}% waves";
pub(crate) const MSG_PULSES: &str = "{number}% pulses";
pub(crate) const MSG_BITS: &str = "{number}% bits";
pub(crate) const MSG_FOLDS: &str = "{number}% folds";
pub(crate) const MSG_HARMONICS: &str = "Harmonics";
pub(crate) const MSG_FOLD: &str = "Fold";
pub(crate) const MSG_NOISE: &str = "{number}% noise";
pub(crate) const MSG_POP: &str = "{number}% pop";
pub(crate) const MSG_SLOW: &str = "{number}% slow";
pub(crate) const MSG_BODY: &str = "Body";
pub(crate) const MSG_BEND: &str = "Bend";
pub(crate) const MSG_SEMITONES: &str = "{number} st";
pub(crate) const MSG_BEND_TIME: &str = "Bend time";
/// What the type offers the Mod Matrix to move, as its Moves picker names it.
pub(crate) const MSG_WAVE_OFFER: &str = "Osc / Wave";
pub(crate) const MSG_HARMONICS_OFFER: &str = "Osc / Harmonics";
pub(crate) const MSG_FOLD_OFFER: &str = "Osc / Fold";
pub(crate) const MSG_ATTACK_OFFER: &str = "Osc / Attack";
pub(crate) const MSG_DECAY_OFFER: &str = "Osc / Decay";
pub(crate) const MSG_BODY_OFFER: &str = "Osc / Body";
pub(crate) const MSG_BEND_OFFER: &str = "Osc / Bend";
pub(crate) const MSG_BEND_TIME_OFFER: &str = "Osc / Bend time";

/// The presets' names.
pub(crate) const MSG_KICK_PRESET: &str = "Kick";
pub(crate) const MSG_TOM_PRESET: &str = "Tom";
pub(crate) const MSG_METAL_PRESET: &str = "Metal";
pub(crate) const MSG_FLAM_PRESET: &str = "Flam";
pub(crate) const MSG_ROLL_PRESET: &str = "Roll";
pub(crate) const MSG_ZAP_PRESET: &str = "Zap";
pub(crate) const MSG_NOISE_HIT_PRESET: &str = "Noise hit";
/// Its picture.
pub(crate) const MSG_HIT_PICTURE: &str = "Hit";
