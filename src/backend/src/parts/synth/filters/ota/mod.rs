// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The OTA: four poles of transconductance amplifiers, smooth and round.

mod sound;

use llamatron_names::spec;

use super::{
    no_own_settings, texts, FilterMode, FilterRate, FilterRules, CUTOFF, DRIVE, ENV_AMOUNT,
    KEY_TRACK, RESONANCE,
};
use crate::parts::{Layout, Offers, Part};

/// How much harder Drive pushes the OTA than the other filters.
const OTA_PUSH: f64 = 1.2;

/// How the OTA is built: low-pass alone, pushed harder, saturating in its loop, at twice the rate when pushed, four
/// stages.
pub(crate) static RULES: FilterRules = FilterRules {
    modes: &[FilterMode::Low],
    push: OTA_PUSH,
    saturates: true,
    rate: FilterRate::Doubled,
    four_stages: true,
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
