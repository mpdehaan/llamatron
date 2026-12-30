// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Growl. Every label but Growl stands until the user names it.

use super::constants;

pub(crate) const MSG_GROWL_NAME: &str = "Growl";
pub(crate) const MSG_OSCILLATORS_HEADING: &str = "OSCILLATORS";
pub(crate) const MSG_MIXER_HEADING: &str = "MIXER";
pub(crate) const MSG_CHARACTER_HEADING: &str = "CHARACTER";
pub(crate) const MSG_OSC1_WAVE: &str = "Wave 1";
pub(crate) const MSG_OSC1_OCTAVE: &str = "Octave 1";
pub(crate) const MSG_OSC2_WAVE: &str = "Wave 2";
pub(crate) const MSG_OSC2_OCTAVE: &str = "Octave 2";
pub(crate) const MSG_DETUNE: &str = "Detune";
pub(crate) const MSG_DETUNE_SHOWN: &str = "{number:+.2f} st";
pub(crate) const MSG_FM: &str = "FM";
pub(crate) const MSG_DUO: &str = "Duo";
pub(crate) const MSG_LEVEL1: &str = "Level 1";
pub(crate) const MSG_LEVEL2: &str = "Level 2";
pub(crate) const MSG_NOISE: &str = "Noise";
pub(crate) const MSG_UNEVEN: &str = "Uneven";
pub(crate) const MSG_DRIFT: &str = "Drift";
/// The waves the wave switch offers.
pub(crate) static MSG_WAVE_NAMES: &[(&str, &str)] = &[
    (constants::TRIANGLE, "Triangle"),
    (constants::SAW, "Saw"),
    (constants::SQUARE, "Square"),
    (constants::PULSE, "Pulse"),
    (constants::NARROW, "Narrow"),
];
/// What the Mod Matrix's pickers call each gauge it moves.
pub(crate) const MSG_DETUNE_OFFER: &str = "Osc 2 / Detune";
pub(crate) const MSG_FM_OFFER: &str = "Osc / FM";
pub(crate) const MSG_LEVEL2_OFFER: &str = "Osc 2 / Level";
pub(crate) const MSG_NOISE_OFFER: &str = "Osc / Noise";
pub(crate) const MSG_UNEVEN_OFFER: &str = "Osc / Uneven";

/// The presets' names.
pub(crate) const MSG_GROWL_BASS_PRESET: &str = "Growl bass";
pub(crate) const MSG_GROWL_LEAD_PRESET: &str = "Growl lead";
pub(crate) const MSG_BAND_GROWL_PRESET: &str = "Band growl";
pub(crate) const MSG_FM_GROWL_PRESET: &str = "FM growl";
