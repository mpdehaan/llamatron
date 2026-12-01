// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3: the acid bass's one oscillator, a saw or its square, tuned in half steps.

mod sound;

use llamatron_names::spec;
use llamatron_strings::marks;

pub use self::sound::*;
use super::{texts, DETUNE, FINE};
use crate::parts::{Control, Layout, Part, Preset, Setting};

pub static ACID_WAVE: Setting = Setting::new(
    spec::ACID_WAVE,
    texts::MSG_ACID_WAVE,
    Control::choice(&[spec::SAW, spec::SQUARE], &texts::MSG_ACID_ACID_WAVE_NAMES),
    Preset::Text(spec::SAW),
);
pub static TUNING: Setting = Setting::new(
    spec::TUNING,
    texts::MSG_TUNING,
    Control::bounded(-12, 12, marks::MSG_SEMITONES_SHOWN),
    Preset::Whole(0),
);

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
