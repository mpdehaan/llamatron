// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Basic.

use crate::constants::spec;

pub(crate) const MSG_BASIC_NAME: &str = "Basic";
/// Basic's oscillators: each one's heading and labels, filled with its number, their short labels, and the names of
/// its waves.
pub const MSG_OSCILLATOR_HEADING: &str = "OSC {number}";
pub(crate) const MSG_OSCILLATOR_DETUNE: &str = "OSC {number} detune";
pub(crate) const MSG_OSCILLATOR_FINE: &str = "OSC {number} fine";
pub(crate) const MSG_OSCILLATOR_LEVEL: &str = "OSC {number} level";
pub(crate) const MSG_SHORT_DETUNE: &str = "Detune";
pub(crate) const MSG_SHORT_LEVEL: &str = "Level";
pub(crate) static MSG_WAVEFORM_NAMES: &[(&str, &str)] = &[
    (spec::OFF, "Off"),
    (spec::SQUARE, "Square"),
    (spec::SAW, "Saw"),
    (spec::SINE, "Sine"),
    (spec::TRIANGLE, "Triangle"),
    (spec::PULSE, "Pulse"),
];
pub(crate) const MSG_LEVEL_OFFER: &str = "Osc (All) / Level";

/// The presets' names.
pub(crate) const MSG_SAW_PRESET: &str = "Saw";
pub(crate) const MSG_SQUARE_PRESET: &str = "Square";
pub(crate) const MSG_TRIANGLE_PRESET: &str = "Triangle";
pub(crate) const MSG_SINE_PRESET: &str = "Sine";
pub(crate) const MSG_PULSE_PRESET: &str = "Pulse";
pub(crate) const MSG_SAW_BASS_PRESET: &str = "Saw bass";
pub(crate) const MSG_SAW_PAD_PRESET: &str = "Saw pad";
pub(crate) const MSG_SQUARE_LEAD_PRESET: &str = "Square lead";
