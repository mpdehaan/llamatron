// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode: one filter as a low-pass, a band-pass, a high-pass or a notch.

mod sound;

use llamatron_names::spec;

use super::texts;
use super::{
    no_own_settings, FilterMode, FilterRate, FilterRules, CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK,
    RESONANCE,
};
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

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

pub static MODE: Setting = Setting {
    key: spec::MODE,
    label: texts::MSG_MODE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::LOW, spec::BAND, spec::HIGH, spec::NOTCH],
        names: &texts::MSG_MULTIMODE_MODES,
    },
    default: Preset::Text(spec::LOW),
    read: Read::AsWritten,
};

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
