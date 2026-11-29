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
pub const MSG_TRIGGER: &str = "Trigger";
pub const MSG_TRIGGER_TIME: &str = "Trigger time";
pub const MSG_SIGNAL: &str = "Signal";
pub const MSG_PING_TIME: &str = "Ping time";
pub const MSG_OPEN: &str = "Open";
pub const MSG_RESPONSE: &str = "Response";
pub const MSG_MEMORY: &str = "Memory";
pub const MSG_AGE: &str = "Age";
pub const MSG_STABILITY: &str = "Stability";
/// A signed share in percent, as Env amount shows it.
pub const MSG_SIGNED_PERCENT: &str = "{number:+}%";
/// The names of the choices.
pub const MSG_SLOPES: [&str; 4] = ["6 dB", "12 dB", "18 dB", "24 dB"];
pub const MSG_MULTIMODE_MODES: [&str; 4] = ["Low-pass", "Band-pass", "High-pass", "Notch"];
pub const MSG_SALLEN_KEY_MODES: [&str; 2] = ["Low-pass", "High-pass"];
pub const MSG_CIRCUITS: [&str; 2] = ["Stock", "Modded"];
pub const MSG_TRIGGERS: [&str; 5] = ["Trigger", "Gate", "Env 1", "Env 2", "Env 3"];
pub const MSG_GATE_MODES: [&str; 2] = ["Lowpass", "Both"];
pub const MSG_SIGNALS: [&str; 3] = ["Oscillator", "Ping", "Both"];
/// Each filter type's name on its picker, and the empty slot's.
pub const MSG_LADDER_NAME: &str = "Ladder";
pub const MSG_DIODE_NAME: &str = "Diode";
pub const MSG_MULTIMODE_NAME: &str = "Multimode";
pub const MSG_OTA_NAME: &str = "OTA";
pub const MSG_LOW_PASS_GATE_NAME: &str = "Low-pass gate";
pub const MSG_SALLEN_KEY_NAME: &str = "Sallen-Key";
pub const MSG_NO_FILTER_NAME: &str = "(none)";
