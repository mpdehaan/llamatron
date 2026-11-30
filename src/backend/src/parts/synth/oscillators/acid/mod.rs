// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3: the acid bass's one oscillator, a saw or its square, tuned in half steps.

mod sound;

use llamatron_names::spec;
use llamatron_strings::marks;

pub use self::sound::*;
use super::texts;
use super::{DETUNE, FINE};
use crate::parts::{Control, Layout, Part, Preset, Read, Setting};

pub static ACID_WAVE: Setting = Setting {
    key: spec::ACID_WAVE,
    label: texts::MSG_ACID_WAVE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::SAW, spec::SQUARE],
        names: &texts::MSG_ACID_ACID_WAVE_NAMES,
    },
    default: Preset::Text(spec::SAW),
    read: Read::AsWritten,
};
pub static TUNING: Setting = Setting {
    key: spec::TUNING,
    label: texts::MSG_TUNING,
    shown: None,
    control: Control::Bounded {
        lowest: -12,
        highest: 12,
        unit: marks::MSG_SEMITONES_SHOWN,
        zero: None,
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};

pub static ACID: Part = Part {
    name: spec::ACID,
    shown_name: texts::MSG_ACID_NAME,
    settings: &[&ACID_WAVE, &TUNING, &DETUNE, &FINE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
