// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sallen-Key: two poles, low-pass or high-pass, a brighter, grittier resonance.

mod sound;

use llamatron_names::spec;

pub use self::sound::*;
use super::texts;
use super::{
    no_own_settings, FilterMode, FilterRate, FilterRules, CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK,
    RESONANCE,
};
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

/// How the Sallen-Key is built: low-pass and high-pass, saturating, at twice the rate when pushed.
pub(crate) static RULES: FilterRules = FilterRules {
    modes: &[FilterMode::Low, FilterMode::High],
    push: 1.0,
    saturates: true,
    rate: FilterRate::Doubled,
    four_stages: false,
    own_settings: no_own_settings,
};

pub static MODE: Setting = Setting {
    key: spec::MODE,
    label: texts::MSG_MODE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::LOW, spec::HIGH],
        names: &texts::MSG_SALLEN_KEY_MODES,
    },
    default: Preset::Text(spec::LOW),
    read: Read::AsWritten,
};

pub static SALLEN_KEY: Part = Part {
    name: spec::SALLEN_KEY,
    shown_name: texts::MSG_SALLEN_KEY_NAME,
    settings: &[&CUTOFF, &RESONANCE, &MODE, &ENV_AMOUNT, &KEY_TRACK, &DRIVE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
