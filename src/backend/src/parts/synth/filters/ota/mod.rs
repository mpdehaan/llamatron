// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The OTA: four poles of transconductance amplifiers, smooth and round.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
use super::{
    no_own_settings, texts, FilterMode, FilterRules, CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK,
    RESONANCE,
};
use crate::parts::{Layout, Offers, Part};

pub(crate) static RULES: FilterRules = FilterRules {
    modes: &[FilterMode::Low],
    push: 1.0,
    own_settings: no_own_settings,
};

pub static OTA: Part = Part {
    name: spec::OTA,
    shown_name: texts::MSG_OTA_NAME,
    settings: &[&CUTOFF, &RESONANCE, &ENV_AMOUNT, &KEY_TRACK, &DRIVE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
