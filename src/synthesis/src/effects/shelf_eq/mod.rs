// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ: a low shelf and a high shelf, each lifting or cutting its end from a frequency of its own, gently at
//! 6 dB an octave as Baxandall's published tone control does, or firmly at 12 dB. At its defaults it is that tone control,
//! at 100 Hz and 10 kHz.

pub(crate) mod constants;
mod gentle;
mod settings;
mod sound;
#[cfg(test)]
mod tests;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;

pub(crate) use self::settings::{ShelfBand, ShelfEqEffect};
pub(crate) use self::sound::*;
use crate::effects::frequency_steps::FrequencySteps;
use crate::effects::knobs::Knob;
use crate::effects::{text as shared, CompiledEffect, EffectEntry};
use crate::pictures::responses::{self, EQUALIZED};
use crate::pictures::{MovedBy, PicturePlan};
use crate::{declared, MatrixOffers};

/// How far either shelf lifts or cuts, in decibels, and how many of its steps make a decibel.
const MOST_DECIBELS: i64 = 15;
const STEPS_A_DECIBEL: i64 = 2;
/// The low shelf's steps, 100 Hz by default.
const LOW_STEPS: FrequencySteps =
    FrequencySteps { hertz: &[50, 80, 100, 150, 200, 300], start: 100 };
/// The high shelf's steps, 10 kHz by default.
const HIGH_STEPS: FrequencySteps =
    FrequencySteps { hertz: &[3_000, 5_000, 8_000, 10_000, 12_000, 16_000], start: 10_000 };
/// The slopes, in decibels an octave: the gentle tone control's, the default, or a firm second-order shelf's.
const SLOPES: [i64; 2] = [6, 12];
const SLOPE_START: i64 = 6;
/// The firm slope's word.
const FIRM_SLOPE: i64 = 12;

/// A shelf's gain, up to its most either way.
const fn gain(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    declared::shelf(name, label, MOST_DECIBELS, STEPS_A_DECIBEL).short(text::MSG_GAIN_SHOWN)
}

/// A shelf's slope, gentle or firm.
const fn slope(name: &'static str, label: &'static str) -> Setting<ListedNumberKind> {
    declared::steps(name, label, &SLOPES, shown::slope)
        .defaulting_to(SLOPE_START)
        .short(shared::MSG_SLOPE_SHOWN)
}

pub(crate) static LOW_FREQ: Setting<ListedNumberKind> =
    LOW_STEPS.key(constants::LOW_FREQ, text::MSG_LOW_FREQ_LABEL).short(shared::MSG_FREQ_SHOWN);
pub(crate) static LOW_GAIN: Setting<WholeKind> =
    gain(constants::LOW_GAIN, text::MSG_LOW_GAIN_LABEL);
pub(crate) static LOW_SLOPE: Setting<ListedNumberKind> =
    slope(constants::LOW_SLOPE, text::MSG_LOW_SLOPE_LABEL);
pub(crate) static HIGH_FREQ: Setting<ListedNumberKind> =
    HIGH_STEPS.key(constants::HIGH_FREQ, text::MSG_HIGH_FREQ_LABEL).short(shared::MSG_FREQ_SHOWN);
pub(crate) static HIGH_GAIN: Setting<WholeKind> =
    gain(constants::HIGH_GAIN, text::MSG_HIGH_GAIN_LABEL);
pub(crate) static HIGH_SLOPE: Setting<ListedNumberKind> =
    slope(constants::HIGH_SLOPE, text::MSG_HIGH_SLOPE_LABEL);

/// Each shelf's keys.
const LOW_BAND: ShelfBand = ShelfBand { frequency: &LOW_FREQ, gain: &LOW_GAIN, slope: &LOW_SLOPE };
const HIGH_BAND: ShelfBand =
    ShelfBand { frequency: &HIGH_FREQ, gain: &HIGH_GAIN, slope: &HIGH_SLOPE };

/// How it is drawn.
pub(crate) const PICTURES: PicturePlan =
    PicturePlan::Pictures(&[responses::entry(MovedBy::Every, |inputs| {
        let eq = ShelfEq::compiled(&ShelfEqEffect::from_data(inputs.part), inputs.rate);
        responses::picture(EQUALIZED, |hertz| eq.response(hertz))
    })]);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            Knob::LowFreq.offer(),
            Knob::LowGain.offer(),
            Knob::HighFreq.offer(),
            Knob::HighGain.offer(),
        ],
    },
    mix: None,
    editor: SavedObjectAccess::of::<ShelfEqEffect>(),
    compiled,
    pictures: PICTURES,
    gain_decibels: 0.1,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::ShelfEq(Box::new(ShelfEq::compiled(&ShelfEqEffect::from_data(data), rate)))
}
