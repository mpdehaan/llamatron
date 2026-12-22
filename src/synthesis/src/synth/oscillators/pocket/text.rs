// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Pocket.

use crate::constants::spec;

pub(crate) const MSG_CHIP_VOICE: &str = "Voice";
pub(crate) static MSG_POCKET_CHIP_VOICE_NAMES: &[(&str, &str)] =
    &[(spec::PULSE, "Pulse"), (spec::WAVE, "Wave"), (spec::NOISE, "Noise")];
pub(crate) const MSG_WAVE_SHAPE: &str = "Wave shape";
pub(crate) static MSG_POCKET_WAVE_SHAPE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SAW, "Saw"),
    (spec::SQUARE, "Square"),
    (spec::SINE, "Sine"),
    (spec::ORGAN, "Organ"),
];
pub(crate) const MSG_SWEEP_PACE: &str = "Sweep pace";
pub(crate) const MSG_SWEEP_DIRECTION: &str = "Sweep goes";
pub(crate) const MSG_SWEEP_STEP: &str = "Sweep step";
pub(crate) const MSG_POCKET_NAME: &str = "Pocket";

/// The presets' names.
pub(crate) const MSG_PULSE_PRESET: &str = "Pulse";
pub(crate) const MSG_SQUARE_PRESET: &str = "Square";
pub(crate) const MSG_THIN_PULSE_PRESET: &str = "Thin pulse";
pub(crate) const MSG_PULSE_PLUCK_PRESET: &str = "Pulse pluck";
pub(crate) const MSG_TRIANGLE_BASS_PRESET: &str = "Triangle bass";
pub(crate) const MSG_SINE_LEAD_PRESET: &str = "Sine lead";
pub(crate) const MSG_NOISE_PRESET: &str = "Noise";
pub(crate) const MSG_FALLING_PULSE_PRESET: &str = "Falling pulse";
