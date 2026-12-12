// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Multimode.

use crate::constants::spec;

pub(crate) static MSG_MULTIMODE_MODES: &[(&str, &str)] = &[
    (spec::BAND, "Band-pass"),
    (spec::HIGH, "High-pass"),
    (spec::LOW, "Low-pass"),
    (spec::NOTCH, "Notch"),
];
pub(crate) const MSG_MULTIMODE_NAME: &str = "Multimode";
