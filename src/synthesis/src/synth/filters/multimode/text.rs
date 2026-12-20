// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Multimode.

use crate::constants::spec;
use crate::synth::filters::text::{MSG_BAND_PASS, MSG_LOW_PASS};

pub(crate) static MSG_MULTIMODE_MODES: &[(&str, &str)] = &[
    (spec::BAND, MSG_BAND_PASS),
    (spec::HIGH, "High-pass"),
    (spec::LOW, MSG_LOW_PASS),
    (spec::NOTCH, "Notch"),
];
pub(crate) const MSG_MULTIMODE_NAME: &str = "Multimode";
