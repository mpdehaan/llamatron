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
pub(crate) static MSG_CIRCUIT_NAMES: &[(&str, &str)] =
    &[(constants::STRING_ENSEMBLE, "String Ensemble")];
