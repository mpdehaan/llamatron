// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the envelopes show: each setting's name, the names of the choices, the units and each type's name.

use crate::constants::file_format::ChipDirection;
use crate::constants::spec;
use crate::synth::constants::part_values;

pub(crate) const MSG_ATTACK_CURVE: &str = "Curve";
pub(crate) const MSG_ATTACK: &str = "Attack";
pub(crate) const MSG_HOLD: &str = "Hold";
pub const MSG_DECAY: &str = "Decay";
pub(crate) const MSG_SNAP: &str = "Snap";
pub(crate) const MSG_SUSTAIN: &str = "Sustain";
pub const MSG_RELEASE: &str = "Release";
pub(crate) const MSG_ADSR_NAME: &str = "ADSR";
pub(crate) const MSG_AR_NAME: &str = "AR";
pub(crate) const MSG_ASR_NAME: &str = "ASR";
pub(crate) const MSG_SID_ADSR_NAME: &str = "SID ADSR";
pub(crate) const MSG_TRIGGER: &str = "Trigger";
pub(crate) static MSG_VACTROL_TRIGGER_NAMES: &[(&str, &str)] =
    &[(spec::TRIGGER, "Trigger"), (spec::GATE, "Gate")];
pub(crate) const MSG_TRIGGER_TIME: &str = "Trigger time";
pub(crate) const MSG_RESPONSE: &str = "Response";
pub(crate) const MSG_MEMORY: &str = "Memory";
pub(crate) const MSG_AGE: &str = "Age";
pub(crate) const MSG_STABILITY: &str = "Stability";
pub(crate) const MSG_VACTROL_NAME: &str = "Vactrol";
pub(crate) const MSG_CIRCUIT: &str = "Circuit";
pub(crate) static MSG_ACID_GATE_CIRCUIT_NAMES: &[(&str, &str)] =
    &[(spec::STOCK, "Stock"), (part_values::MODDED, "Modded")];
pub(crate) const MSG_ACCENT: &str = "Accent level";
pub(crate) const MSG_ACCENT_THRESHOLD: &str = "Accent at";
pub(crate) const MSG_ACID_GATE_ACCENT_THRESHOLD_UNIT: &str = "velocity {number}";
pub(crate) const MSG_ACCENT_SWEEP: &str = "Accent sweep";
pub(crate) const MSG_ACCENT_DECAY: &str = "Accent decay";
pub(crate) const MSG_AMP_DECAY: &str = "Amp decay";
pub(crate) const MSG_SOFT_ATTACK: &str = "Soft attack";
pub(crate) const MSG_ACID_GATE_NAME: &str = "Acid gate";
pub(crate) const MSG_START_LEVEL: &str = "Start level";
pub(crate) const MSG_LEVEL_PACE: &str = "Level pace";
pub(crate) const MSG_LEVEL_DIRECTION: &str = "Level goes";
pub(crate) static MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES: &[(&str, &str)] =
    &[(ChipDirection::DOWN, "Down"), (ChipDirection::UP, "Up")];
pub(crate) const MSG_CHIP_STEPS_NAME: &str = "Chip steps";
pub(crate) const MSG_OFF_NAME: &str = "Off";
