// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter: plain Butterworth filters with no character and no resonance, a low cut that takes away rumble and
//! a high cut that takes away treble past hearing, each at a common cut point and a slope of 12 or 24 dB an octave.

pub(crate) mod constants;
mod settings;
mod sound;
#[cfg(test)]
mod tests;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;

pub(crate) use self::settings::CutFilterEffect;
pub(crate) use self::sound::*;
use crate::effects::frequency_steps::{FrequencySteps, OFF_HERTZ};
use crate::effects::{text as shared, CompiledEffect, EffectEntry};
use crate::pictures::responses::{self, FILTERED};
use crate::pictures::{MovedBy, PicturePlan};
use crate::{declared, MatrixOffers};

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

pub(crate) static LOW_FREQ: Setting<ListedNumberKind> =
    LOW_STEPS.key(constants::LOW_FREQ, text::MSG_LOW_FREQ_LABEL).short(shared::MSG_FREQ_SHOWN);
pub(crate) static LOW_SLOPE: Setting<ListedNumberKind> =
    declared::steps(constants::LOW_SLOPE, text::MSG_LOW_SLOPE_LABEL, &SLOPES, shown::slope)
        .defaulting_to(LOW_SLOPE_START)
        .short(shared::MSG_SLOPE_SHOWN);
pub(crate) static HIGH_FREQ: Setting<ListedNumberKind> =
    HIGH_STEPS.key(constants::HIGH_FREQ, text::MSG_HIGH_FREQ_LABEL).short(shared::MSG_FREQ_SHOWN);
pub(crate) static HIGH_SLOPE: Setting<ListedNumberKind> =
    declared::steps(constants::HIGH_SLOPE, text::MSG_HIGH_SLOPE_LABEL, &SLOPES, shown::slope)
        .defaulting_to(HIGH_SLOPE_START)
        .short(shared::MSG_SLOPE_SHOWN);

/// How it is drawn.
pub(crate) const PICTURES: PicturePlan =
    PicturePlan::Pictures(&[responses::entry(MovedBy::Every, |inputs| {
        let filter = CutFilter::compiled(&CutFilterEffect::from_data(inputs.part), inputs.rate);
        responses::picture(FILTERED, |hertz| filter.response(hertz))
    })]);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: None,
    editor: SavedObjectAccess::of::<CutFilterEffect>(),
    compiled,
    pictures: PICTURES,
    gain_decibels: 0.1,
    made_for: None,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::CutFilter(Box::new(CutFilter::compiled(
        &CutFilterEffect::from_data(data),
        rate,
    )))
}
