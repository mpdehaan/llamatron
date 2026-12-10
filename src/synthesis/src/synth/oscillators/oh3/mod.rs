// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3: the acid bass's one oscillator, a saw or its square, tuned in half steps.

pub mod preset;
pub mod settings;
mod sound;

use llamatron_core::editing::word::Word;
use llamatron_strings::marks;

use self::settings::AcidWave;
pub use self::sound::*;
use super::{text, DETUNE, FINE};
use crate::constants::spec;
use crate::{Control, Layout, Part, Preset, Setting};

pub static ACID_WAVE: Setting = Setting::new(
    spec::ACID_WAVE,
    text::MSG_ACID_WAVE,
    Control::choice(AcidWave::WORDS, &text::MSG_ACID_ACID_WAVE_NAMES),
    Preset::Text(spec::SAW),
);
pub static TUNING: Setting = Setting::new(
    spec::TUNING,
    text::MSG_TUNING,
    Control::bounded(-12, 12, marks::MSG_SEMITONES_SHOWN),
    Preset::Whole(0),
);

pub static ACID: Part = Part {
    name: spec::OH3,
    shown_name: text::MSG_ACID_NAME,
    settings: &[&ACID_WAVE, &TUNING, &DETUNE, &FINE],
    layout: Layout::Object,
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
