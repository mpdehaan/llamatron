// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ: a low shelf and a high shelf, each lifting or cutting its end from a frequency of its own, gently at
//! 6 dB an octave as the classic hi-fi tone control does, or firmly at 12 dB. At its defaults it is that tone control,
//! at 100 Hz and 10 kHz.

pub mod constants;
mod gentle;
mod settings;
mod sound;
#[cfg(test)]
mod tests;
pub mod text;

pub use self::settings::{ShelfBand, ShelfEqEffect};
pub use self::sound::*;
use crate::constants::spec;
use crate::effects::frequency_steps::FrequencySteps;
use crate::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, StepFormat};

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

const GAIN: Control = Control::Shelf { most: MOST_DECIBELS, steps_a_decibel: STEPS_A_DECIBEL };

pub static LOW_FREQ: Setting = Setting {
    shown: Some(text::MSG_FREQ_SHOWN),
    ..Setting::new(
        constants::LOW_FREQ,
        text::MSG_LOW_FREQ_LABEL,
        LOW_STEPS.control(),
        Preset::Whole(LOW_STEPS.start),
    )
};
pub static LOW_GAIN: Setting = Setting {
    shown: Some(text::MSG_GAIN_SHOWN),
    ..Setting::new(constants::LOW_GAIN, text::MSG_LOW_GAIN_LABEL, GAIN, Preset::Whole(0))
};
pub static LOW_SLOPE: Setting = Setting {
    shown: Some(text::MSG_SLOPE_SHOWN),
    ..Setting::new(
        constants::LOW_SLOPE,
        text::MSG_LOW_SLOPE_LABEL,
        Control::Steps { values: &SLOPES, format: StepFormat::Slope },
        Preset::Whole(SLOPE_START),
    )
};
pub static HIGH_FREQ: Setting = Setting {
    shown: Some(text::MSG_FREQ_SHOWN),
    ..Setting::new(
        constants::HIGH_FREQ,
        text::MSG_HIGH_FREQ_LABEL,
        HIGH_STEPS.control(),
        Preset::Whole(HIGH_STEPS.start),
    )
};
pub static HIGH_GAIN: Setting = Setting {
    shown: Some(text::MSG_GAIN_SHOWN),
    ..Setting::new(constants::HIGH_GAIN, text::MSG_HIGH_GAIN_LABEL, GAIN, Preset::Whole(0))
};
pub static HIGH_SLOPE: Setting = Setting {
    shown: Some(text::MSG_SLOPE_SHOWN),
    ..Setting::new(
        constants::HIGH_SLOPE,
        text::MSG_HIGH_SLOPE_LABEL,
        Control::Steps { values: &SLOPES, format: StepFormat::Slope },
        Preset::Whole(SLOPE_START),
    )
};

pub static SHELF_EQ: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[&LOW_FREQ, &LOW_GAIN, &LOW_SLOPE, &HIGH_FREQ, &HIGH_GAIN, &HIGH_SLOPE],
    layout: Layout::Columns(&[
        Column {
            heading: Some(text::MSG_LOW_HEADING),
            items: &[
                LayoutItem::Setting(&LOW_FREQ),
                LayoutItem::Setting(&LOW_GAIN),
                LayoutItem::Setting(&LOW_SLOPE),
            ],
        },
        Column {
            heading: Some(text::MSG_HIGH_HEADING),
            items: &[
                LayoutItem::Setting(&HIGH_FREQ),
                LayoutItem::Setting(&HIGH_GAIN),
                LayoutItem::Setting(&HIGH_SLOPE),
            ],
        },
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers {
        sources: &[],
        destinations: &[
            spec::BLOCK_LOW_FREQ,
            spec::BLOCK_LOW_GAIN,
            spec::BLOCK_HIGH_FREQ,
            spec::BLOCK_HIGH_GAIN,
        ],
    },
    unhooks: &[],
};
