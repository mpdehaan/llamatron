// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the filters' settings show: each setting's name, beside the Filter's own label, and the names of its
//! choices.

pub const MSG_CUTOFF: &str = "Cutoff";
pub const MSG_RESONANCE: &str = "Resonance";
pub const MSG_ENV_AMOUNT: &str = "Env amount";
pub const MSG_KEY_TRACK: &str = "Key track";
pub const MSG_DRIVE: &str = "Drive";
pub const MSG_SLOPE: &str = "Slope";
pub const MSG_BASS_COMPENSATION: &str = "Bass comp";
pub const MSG_MODE: &str = "Mode";
pub const MSG_FILTER_FM: &str = "Filter FM";
pub const MSG_CIRCUIT: &str = "Circuit";
/// A signed share in percent, as Env amount shows it.
pub const MSG_SIGNED_PERCENT: &str = "{number:+}%";
/// The names of the choices.
pub const MSG_SLOPES: [&str; 4] = ["6 dB", "12 dB", "18 dB", "24 dB"];
pub const MSG_MULTIMODE_MODES: [&str; 4] = ["Low-pass", "Band-pass", "High-pass", "Notch"];
pub const MSG_SALLEN_KEY_MODES: [&str; 2] = ["Low-pass", "High-pass"];
pub const MSG_CIRCUITS: [&str; 2] = ["Stock", "Modded"];
/// Each filter type's name on its picker, and the empty slot's.
pub const MSG_LADDER_NAME: &str = "Ladder";
pub const MSG_DIODE_NAME: &str = "Diode";
pub const MSG_MULTIMODE_NAME: &str = "Multimode";
pub const MSG_OTA_NAME: &str = "OTA";
pub const MSG_SALLEN_KEY_NAME: &str = "Sallen-Key";
pub const MSG_NO_FILTER_NAME: &str = "(none)";
