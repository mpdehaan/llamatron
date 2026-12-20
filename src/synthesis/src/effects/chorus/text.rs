// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the chorus shows.

use super::constants;

pub(crate) const MSG_NAME_SHOWN: &str = "Chorus";
pub(crate) const MSG_CIRCUIT_LABEL: &str = "FX {number} circuit";
pub(crate) const MSG_CIRCUIT_SHOWN: &str = "Circuit";
pub(crate) const MSG_DEPTH_LABEL: &str = "FX {number} depth";
pub(crate) const MSG_DEPTH_SHOWN: &str = "Depth";
pub(crate) const MSG_TONE_LABEL: &str = "FX {number} tone";
pub(crate) const MSG_TONE_SHOWN: &str = "Tone";
pub(crate) const MSG_AGE_LABEL: &str = "FX {number} age";
pub(crate) const MSG_AGE_SHOWN: &str = "Age";
pub(crate) const MSG_WIDTH_LABEL: &str = "FX {number} width";
pub(crate) const MSG_WIDTH_SHOWN: &str = "Width";
pub(crate) static MSG_CIRCUIT_NAMES: &[(&str, &str)] =
    &[(constants::ENSEMBLE_1, "Ensemble"), (constants::SLOW, "Slow")];
