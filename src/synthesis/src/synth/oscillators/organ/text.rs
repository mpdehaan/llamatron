// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of the Organ.

use super::constants;

pub(crate) const MSG_ORGAN_NAME: &str = "Organ";
pub(crate) const MSG_DRAWBARS_HEADING: &str = "DRAWBARS";
pub(crate) const MSG_PERCUSSION_HEADING: &str = "PERCUSSION";
pub(crate) const MSG_TONE_HEADING: &str = "TONE";
/// The drawbars' footages, 16' to 1'.
pub(crate) const MSG_DRAWBARS: [&str; super::sound::DRAWBAR_COUNT] =
    ["16'", "5⅓'", "8'", "4'", "2⅔'", "2'", "1⅗'", "1⅓'", "1'"];
/// The drawbars as the Mod Matrix's Moves picker names them.
pub(crate) const MSG_DRAWBAR_OFFERS: [&str; super::sound::DRAWBAR_COUNT] = [
    "Osc / 16'",
    "Osc / 5⅓'",
    "Osc / 8'",
    "Osc / 4'",
    "Osc / 2⅔'",
    "Osc / 2'",
    "Osc / 1⅗'",
    "Osc / 1⅓'",
    "Osc / 1'",
];
pub(crate) const MSG_PERCUSSION: &str = "Percussion";
pub(crate) const MSG_HARMONIC: &str = "Harmonic";
pub(crate) const MSG_DECAY: &str = "Decay";
pub(crate) const MSG_VOLUME: &str = "Volume";
pub(crate) const MSG_KEY_CLICK: &str = "Key Click";
pub(crate) const MSG_LEAKAGE: &str = "Leakage";
pub(crate) const MSG_WHEEL_AGE: &str = "Wheel Age";
pub(crate) const MSG_VIBRATO: &str = "Vibrato";
pub(crate) static MSG_PERCUSSION_NAMES: &[(&str, &str)] =
    &[(constants::OFF, "Off"), (constants::ON, "On")];
pub(crate) static MSG_HARMONIC_NAMES: &[(&str, &str)] =
    &[(constants::SECOND, "2nd"), (constants::THIRD, "3rd")];
pub(crate) static MSG_DECAY_NAMES: &[(&str, &str)] =
    &[(constants::FAST, "Fast"), (constants::SLOW, "Slow")];
pub(crate) static MSG_VOLUME_NAMES: &[(&str, &str)] =
    &[(constants::NORMAL, "Normal"), (constants::SOFT, "Soft")];
pub(crate) static MSG_VIBRATO_NAMES: &[(&str, &str)] = &[
    (constants::OFF, "Off"),
    (constants::V1, "V1"),
    (constants::V2, "V2"),
    (constants::V3, "V3"),
    (constants::C1, "C1"),
    (constants::C2, "C2"),
    (constants::C3, "C3"),
];

/// The presets' names.
pub(crate) const MSG_ROTARY_ORGAN_SLOW_PRESET: &str = "Rotary Organ (Slow)";
pub(crate) const MSG_ROTARY_ORGAN_FAST_PRESET: &str = "Rotary Organ (Fast)";
pub(crate) const MSG_ORGAN_PRESET: &str = "Organ";
pub(crate) const MSG_FULL_ORGAN_PRESET: &str = "Full organ";
pub(crate) const MSG_PERCUSSION_ORGAN_PRESET: &str = "Percussion organ";
pub(crate) const MSG_FLUTE_ORGAN_PRESET: &str = "Flute organ";
