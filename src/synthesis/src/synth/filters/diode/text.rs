// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Diode.

use crate::constants::spec;
use crate::synth::constants::part_values;

pub(crate) const MSG_FILTER_FM: &str = "Filter FM";
pub(crate) static MSG_CIRCUITS: &[(&str, &str)] =
    &[(spec::STOCK, "Stock"), (part_values::MODDED, "Modded")];
pub(crate) const MSG_DIODE_NAME: &str = "Diode";
