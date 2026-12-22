// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of PowerCart.

use crate::constants::spec;

pub(crate) const MSG_POWER_CART_NAME: &str = "PowerCart";
pub(crate) const MSG_CHIP_HEADING: &str = "CHIP";
pub(crate) const MSG_SWEEP_HEADING: &str = "SWEEP";
pub(crate) const MSG_VOICE: &str = "Voice";
/// The Voices and the Channels, beside the words the file writes.
pub(crate) static MSG_VOICE_NAMES: &[(&str, &str)] =
    &[(spec::PULSE, "Pulse"), (spec::TRIANGLE, "Triangle"), (spec::NOISE, "Noise")];
pub(crate) const MSG_DIRECTION: &str = "Direction";
pub(crate) const MSG_STEP: &str = "Step";
pub(crate) const MSG_CHANNEL: &str = "Channel";
pub(crate) static MSG_CHANNEL_NAMES: &[(&str, &str)] = &[(spec::FIRST, "1"), (spec::SECOND, "2")];
pub(crate) const MSG_CHIP_TUNING: &str = "Chip tuning";
pub(crate) const MSG_CONSOLE_TONE: &str = "Console tone";

/// The presets' names.
pub(crate) const MSG_PULSE_PRESET: &str = "Pulse";
pub(crate) const MSG_SQUARE_PRESET: &str = "Square";
pub(crate) const MSG_THIN_PULSE_PRESET: &str = "Thin pulse";
pub(crate) const MSG_PULSE_PLUCK_PRESET: &str = "Pulse pluck";
pub(crate) const MSG_TRIANGLE_BASS_PRESET: &str = "Triangle bass";
pub(crate) const MSG_NOISE_PRESET: &str = "Noise";
pub(crate) const MSG_SHORT_NOISE_PRESET: &str = "Short noise";
pub(crate) const MSG_FALLING_PULSE_PRESET: &str = "Falling pulse";
