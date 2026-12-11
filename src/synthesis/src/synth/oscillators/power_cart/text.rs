// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of PowerCart.

use crate::constants::spec;

pub const MSG_POWER_CART_NAME: &str = "PowerCart";
pub const MSG_CHIP_HEADING: &str = "CHIP";
pub const MSG_SWEEP_HEADING: &str = "SWEEP";
pub const MSG_VOICE: &str = "Voice";
/// The Voices and the Channels, beside the words the file writes.
pub static MSG_VOICE_NAMES: &[(&str, &str)] =
    &[(spec::PULSE, "Pulse"), (spec::TRIANGLE, "Triangle"), (spec::NOISE, "Noise")];
pub const MSG_PACE: &str = "Pace";
pub const MSG_DIRECTION: &str = "Direction";
pub const MSG_STEP: &str = "Step";
pub const MSG_CHANNEL: &str = "Channel";
pub static MSG_CHANNEL_NAMES: &[(&str, &str)] = &[(spec::FIRST, "1"), (spec::SECOND, "2")];
pub const MSG_CHIP_TUNING: &str = "Chip tuning";
pub const MSG_CONSOLE_TONE: &str = "Console tone";
