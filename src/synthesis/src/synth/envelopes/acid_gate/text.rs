// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Acid gate.

use crate::constants::spec;
use crate::synth::constants::part_values;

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
