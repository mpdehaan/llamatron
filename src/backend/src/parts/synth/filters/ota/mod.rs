// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The OTA: four poles of transconductance amplifiers, smooth and round.

mod sound;

use llamatron_names::spec;

use super::{CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::parts::{Layout, Part};

pub static OTA: Part = Part {
    name: spec::OTA,
    shown_name: "",
    settings: &[&CUTOFF, &RESONANCE, &ENV_AMOUNT, &KEY_TRACK, &DRIVE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
};
