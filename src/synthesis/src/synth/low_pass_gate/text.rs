// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the low-pass gate shows, in the Filter's place and in the Amp's: each setting's name, the names of the
//! choices, and its name on either picker.

use crate::constants::spec;

pub const MSG_TRIGGER: &str = "Trigger";
pub const MSG_TRIGGER_TIME: &str = "Trigger time";
pub const MSG_MODE: &str = "Mode";
pub const MSG_SIGNAL: &str = "Signal";
pub const MSG_PING_TIME: &str = "Ping time";
pub const MSG_RESONANCE: &str = "Resonance";
pub const MSG_OPEN: &str = "Open";
pub const MSG_KEY_TRACK: &str = "Key track";
pub const MSG_RESPONSE: &str = "Response";
pub const MSG_MEMORY: &str = "Memory";
pub const MSG_AGE: &str = "Age";
pub const MSG_STABILITY: &str = "Stability";
/// What lights the gate in the Filter's place, and in the Amp's.
pub static MSG_TRIGGERS_IN_FILTER: &[(&str, &str)] = &[
    (spec::TRIGGER, "Trigger"),
    (spec::GATE, "Gate"),
    (spec::ENV1, "Env 1"),
    (spec::ENV2, "Env 2"),
    (spec::ENV3, "Env 3"),
];
pub static MSG_TRIGGERS_IN_AMP: &[(&str, &str)] =
    &[(spec::TRIGGER, "Trigger"), (spec::GATE, "Gate"), (spec::ENV1, "Env 1")];
/// What the gate shuts in the Filter's place, and in the Amp's.
pub static MSG_GATE_MODES_IN_FILTER: &[(&str, &str)] =
    &[(spec::BOTH, "Both"), (spec::LOWPASS, "Lowpass")];
pub static MSG_GATE_MODES_IN_AMP: &[(&str, &str)] =
    &[(spec::BOTH, "Both"), (spec::LOWPASS, "Lowpass"), (spec::VCA, "VCA")];
pub static MSG_SIGNALS: &[(&str, &str)] =
    &[(spec::OSCILLATOR, "Oscillator"), (spec::PING, "Ping"), (spec::BOTH, "Both")];
pub const MSG_LOW_PASS_GATE_NAME: &str = "Low-pass gate";
