// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the filters' settings show: each setting's name, beside the Filter's own label, and the names of its
//! choices.

use crate::constants::spec;
use crate::synth::constants::part_values;

pub const MSG_CUTOFF: &str = "Cutoff";
pub(crate) const MSG_RESONANCE: &str = "Resonance";
pub(crate) const MSG_ENV_AMOUNT: &str = "Env amount";
pub(crate) const MSG_KEY_TRACK: &str = "Key track";
pub(crate) const MSG_DRIVE: &str = "Drive";
pub(crate) const MSG_SLOPE: &str = "Slope";
pub(crate) const MSG_BASS_COMPENSATION: &str = "Bass comp";
pub(crate) const MSG_MODE: &str = "Mode";
pub(crate) const MSG_FILTER_FM: &str = "Filter FM";
pub(crate) const MSG_CIRCUIT: &str = "Circuit";
pub(crate) static MSG_MULTIMODE_MODES: &[(&str, &str)] = &[
    (spec::BAND, "Band-pass"),
    (spec::HIGH, "High-pass"),
    (spec::LOW, "Low-pass"),
    (spec::NOTCH, "Notch"),
];
pub(crate) static MSG_CIRCUITS: &[(&str, &str)] =
    &[(spec::STOCK, "Stock"), (part_values::MODDED, "Modded")];
/// Each filter type's name on its picker, and the empty slot's.
pub(crate) const MSG_LADDER_NAME: &str = "Ladder";
pub(crate) const MSG_DIODE_NAME: &str = "Diode";
pub(crate) const MSG_MULTIMODE_NAME: &str = "Multimode";
