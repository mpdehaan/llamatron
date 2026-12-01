// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode: one filter as a low-pass, a band-pass, a high-pass or a notch.

mod sound;

use llamatron_names::spec;

use super::{
    no_own_settings, texts, FilterMode, FilterRate, FilterRules, CUTOFF, DRIVE, ENV_AMOUNT,
    KEY_TRACK, RESONANCE,
};
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting};

/// How the Multimode is built: every mode, its saturation outside the loop, at twice the rate when driven.
pub(crate) static RULES: FilterRules = FilterRules {
    modes: &[
        FilterMode::Low,
        FilterMode::Band,
        FilterMode::High,
        FilterMode::Notch,
    ],
    push: 1.0,
    saturates: false,
    rate: FilterRate::Doubled,
    four_stages: false,
    own_settings: no_own_settings,
};

pub static MODE: Setting = Setting::new(
    spec::MODE,
    texts::MSG_MODE,
    Control::choice(
        &[spec::LOW, spec::BAND, spec::HIGH, spec::NOTCH],
        &texts::MSG_MULTIMODE_MODES,
    ),
    Preset::Text(spec::LOW),
);

pub static MULTIMODE: Part = Part {
    name: spec::MULTIMODE,
    shown_name: texts::MSG_MULTIMODE_NAME,
    settings: &[&CUTOFF, &RESONANCE, &MODE, &ENV_AMOUNT, &KEY_TRACK, &DRIVE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
