// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Growl.

use super::constants::{HARD, SOFT};
use crate::constants::spec;
use crate::synth::filters::text::{MSG_BAND_PASS, MSG_LOW_PASS};

pub(crate) const MSG_GROWL_NAME: &str = "Growl";
pub(crate) const MSG_PEAK: &str = "Peak";
pub(crate) const MSG_UNEVEN: &str = "Uneven";
pub(crate) static MSG_PEAKS: &[(&str, &str)] = &[(HARD, "Hard"), (SOFT, "Soft")];
/// Its Mode offers only the circuit's two outputs, by name.
pub(crate) static MSG_GROWL_MODES: &[(&str, &str)] =
    &[(spec::BAND, MSG_BAND_PASS), (spec::LOW, MSG_LOW_PASS)];
