// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the low-pass gate shows, in the Filter's place and in the Amp's: each setting's name, the names of the
//! choices, and its name on either picker.

use crate::constants::spec;

pub(crate) const MSG_TRIGGER: &str = "Trigger";
pub(crate) const MSG_TRIGGER_TIME: &str = "Trigger time";
pub(crate) const MSG_MODE: &str = "Mode";
pub(crate) const MSG_SIGNAL: &str = "Signal";
pub(crate) const MSG_PING_TIME: &str = "Ping time";
pub(crate) const MSG_RESONANCE: &str = "Resonance";
pub(crate) const MSG_OPEN: &str = "Open";
pub(crate) const MSG_KEY_TRACK: &str = "Key track";
pub(crate) const MSG_RESPONSE: &str = "Response";
pub(crate) const MSG_MEMORY: &str = "Memory";
pub(crate) const MSG_AGE: &str = "Age";
pub(crate) const MSG_STABILITY: &str = "Stability";
/// What lights the gate in the Filter's place, and in the Amp's.
pub(crate) static MSG_TRIGGERS_IN_FILTER: &[(&str, &str)] = &[
    (spec::TRIGGER, "Trigger"),
    (spec::GATE, "Gate"),
    (spec::ENV1, "Env 1"),
    (spec::ENV2, "Env 2"),
    (spec::ENV3, "Env 3"),
];
pub(crate) static MSG_TRIGGERS_IN_AMP: &[(&str, &str)] =
    &[(spec::TRIGGER, "Trigger"), (spec::GATE, "Gate"), (spec::ENV1, "Env 1")];
/// What the gate shuts in the Filter's place, and in the Amp's.
pub(crate) static MSG_GATE_MODES_IN_FILTER: &[(&str, &str)] =
    &[(spec::BOTH, "Both"), (spec::LOWPASS, "Lowpass")];
pub(crate) static MSG_GATE_MODES_IN_AMP: &[(&str, &str)] =
    &[(spec::BOTH, "Both"), (spec::LOWPASS, "Lowpass"), (spec::VCA, "VCA")];
pub(crate) static MSG_SIGNALS: &[(&str, &str)] =
    &[(spec::OSCILLATOR, "Oscillator"), (spec::PING, "Ping"), (spec::BOTH, "Both")];
pub(crate) const MSG_LOW_PASS_GATE_NAME: &str = "Low-pass gate";
