// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the envelopes show: each setting's name, the names of the choices, the units and each type's name.

use crate::constants::file_format::ChipDirection;
use crate::constants::spec;
use crate::synth::constants::part_values;

pub const MSG_ATTACK_CURVE: &str = "Curve";
pub const MSG_ATTACK: &str = "Attack";
pub const MSG_HOLD: &str = "Hold";
pub const MSG_DECAY: &str = "Decay";
pub const MSG_SNAP: &str = "Snap";
pub const MSG_SUSTAIN: &str = "Sustain";
pub const MSG_RELEASE: &str = "Release";
pub const MSG_ADSR_NAME: &str = "ADSR";
pub const MSG_AR_NAME: &str = "AR";
pub const MSG_ASR_NAME: &str = "ASR";
pub const MSG_SID_ADSR_NAME: &str = "SID ADSR";
pub const MSG_TRIGGER: &str = "Trigger";
pub static MSG_VACTROL_TRIGGER_NAMES: &[(&str, &str)] =
    &[(spec::TRIGGER, "Trigger"), (spec::GATE, "Gate")];
pub const MSG_TRIGGER_TIME: &str = "Trigger time";
pub const MSG_RESPONSE: &str = "Response";
pub const MSG_MEMORY: &str = "Memory";
pub const MSG_AGE: &str = "Age";
pub const MSG_STABILITY: &str = "Stability";
pub const MSG_VACTROL_NAME: &str = "Vactrol";
pub const MSG_CIRCUIT: &str = "Circuit";
pub static MSG_ACID_GATE_CIRCUIT_NAMES: &[(&str, &str)] =
    &[(spec::STOCK, "Stock"), (part_values::MODDED, "Modded")];
pub const MSG_ACCENT: &str = "Accent level";
pub const MSG_ACCENT_THRESHOLD: &str = "Accent at";
pub const MSG_ACID_GATE_ACCENT_THRESHOLD_UNIT: &str = "velocity {number}";
pub const MSG_ACCENT_SWEEP: &str = "Accent sweep";
pub const MSG_ACCENT_DECAY: &str = "Accent decay";
pub const MSG_AMP_DECAY: &str = "Amp decay";
pub const MSG_SOFT_ATTACK: &str = "Soft attack";
pub const MSG_ACID_GATE_NAME: &str = "Acid gate";
pub const MSG_START_LEVEL: &str = "Start level";
pub const MSG_LEVEL_PACE: &str = "Level pace";
pub const MSG_LEVEL_DIRECTION: &str = "Level goes";
pub static MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES: &[(&str, &str)] =
    &[(ChipDirection::DOWN, "Down"), (ChipDirection::UP, "Up")];
pub const MSG_CHIP_STEPS_NAME: &str = "Chip steps";
pub const MSG_OFF_NAME: &str = "Off";
