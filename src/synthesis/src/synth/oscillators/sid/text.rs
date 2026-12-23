// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of SID.

use crate::constants::spec;

pub(crate) const MSG_WAVE: &str = "Wave";
pub(crate) static MSG_SID_WAVE_NAMES: &[(&str, &str)] = &[
    (spec::TRIANGLE, "Triangle"),
    (spec::SAW, "Saw"),
    (spec::PULSE, "Pulse"),
    (spec::NOISE, "Noise"),
];
pub(crate) const MSG_PULSE_WIDTH: &str = "Pulse width";
pub(crate) const MSG_RING_ON: &str = "Ring";
pub(crate) const MSG_SYNC_ON: &str = "Sync";
pub(crate) const MSG_INTERVAL: &str = "Interval";
pub(crate) const MSG_ARPEGGIO: &str = "Arpeggio";
pub(crate) const MSG_ARPEGGIO_SPEED: &str = "Speed";
pub(crate) const MSG_FRAME_RATE: &str = "Frame rate";
pub(crate) const MSG_SID_NAME: &str = "SID";
pub(crate) const MSG_INTERVAL_OFFER: &str = "Osc / Interval";

/// The presets' names.
pub(crate) const MSG_PULSE_PRESET: &str = "Pulse";
pub(crate) const MSG_SAW_PRESET: &str = "Saw";
pub(crate) const MSG_TRIANGLE_PRESET: &str = "Triangle";
pub(crate) const MSG_NOISE_PRESET: &str = "Noise";
pub(crate) const MSG_PULSE_ARPEGGIO_PRESET: &str = "Pulse arpeggio";
/// Its picture of the arpeggio.
pub(crate) const MSG_ARPEGGIO_PICTURE: &str = "Arpeggio";
