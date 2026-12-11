// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter: plain Butterworth filters with no character and no resonance, a low cut that takes away rumble and
//! a high cut that takes away treble past hearing, each at a common cut point and a slope of 12 or 24 dB an octave.

pub mod constants;
mod settings;
mod sound;
#[cfg(test)]
mod tests;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::Described;
use llamatron_core::editing::edited::{Edited, Editor};
use llamatron_core::editing::kinds::step::Step;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::shown;

pub use self::settings::CutFilterEffect;
pub use self::sound::*;
use crate::effects::frequency_steps::{FrequencySteps, OFF_HERTZ};
use crate::effects::{Entry, Kind};
use crate::{keys, Offers};

/// The low cut's steps, Off first, starting on 20 Hz to take away rumble.
const LOW_STEPS: FrequencySteps =
    FrequencySteps { hertz: &[OFF_HERTZ, 20, 30, 40, 60, 80, 120], start: 20 };

/// The high cut's steps, Off first, then rising, starting on 20 kHz, past what is heard.
const HIGH_STEPS: FrequencySteps = FrequencySteps {
    hertz: &[OFF_HERTZ, 10_000, 12_000, 14_000, 16_000, 18_000, 20_000],
    start: 20_000,
};

/// The slopes, in decibels an octave: one Butterworth pair of poles, or two.
const SLOPES: [i64; 2] = [12, 24];
/// The low cut starts on the steeper slope, for rumble, and the high cut on the gentler, so the top does not darken.
const LOW_SLOPE_START: i64 = 24;
const HIGH_SLOPE_START: i64 = 12;

pub static LOW_FREQ: SettingDeclaration<Step> =
    LOW_STEPS.key(constants::LOW_FREQ, text::MSG_LOW_FREQ_LABEL).short(text::MSG_FREQ_SHOWN);
pub static LOW_SLOPE: SettingDeclaration<Step> =
    keys::steps(constants::LOW_SLOPE, text::MSG_LOW_SLOPE_LABEL, &SLOPES, shown::slope)
        .starting(LOW_SLOPE_START)
        .short(text::MSG_SLOPE_SHOWN);
pub static HIGH_FREQ: SettingDeclaration<Step> =
    HIGH_STEPS.key(constants::HIGH_FREQ, text::MSG_HIGH_FREQ_LABEL).short(text::MSG_FREQ_SHOWN);
pub static HIGH_SLOPE: SettingDeclaration<Step> =
    keys::steps(constants::HIGH_SLOPE, text::MSG_HIGH_SLOPE_LABEL, &SLOPES, shown::slope)
        .starting(HIGH_SLOPE_START)
        .short(text::MSG_SLOPE_SHOWN);

pub const ENTRY: Entry = Entry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: Offers::NOTHING,
    mix: None,
    editor: Editor::of::<CutFilterEffect>(),
    compiled,
    names: CutFilterEffect::names,
};

fn compiled(data: &Data, rate: f64) -> Kind {
    Kind::CutFilter(Box::new(CutFilter::compiled(&CutFilterEffect::from_data(data), rate)))
}
