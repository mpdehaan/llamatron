// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ: a low shelf and a high shelf, each lifting or cutting its end from a frequency of its own, gently at
//! 6 dB an octave as the classic hi-fi tone control does, or firmly at 12 dB. At its defaults it is that tone control,
//! at 100 Hz and 10 kHz.

mod gentle;
pub mod names;
mod sound;
#[cfg(test)]
mod tests;
pub mod texts;

use llamatron_names::{frequency_words as words, spec};
use llamatron_strings::synths;

pub use self::sound::*;
use crate::parts::effects::frequency_steps::FrequencySteps;
use crate::parts::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Setting};

/// How far either shelf lifts or cuts, in decibels, and how many of its steps make a decibel.
const MOST_DECIBELS: i64 = 15;
const STEPS_A_DECIBEL: i64 = 2;

/// The low shelf's steps, 100 Hz by default.
const LOW_STEPS: FrequencySteps = FrequencySteps {
    words: &[
        words::HZ_50,
        words::HZ_80,
        words::HZ_100,
        words::HZ_150,
        words::HZ_200,
        words::HZ_300,
    ],
    shown: &[
        synths::MSG_50_HZ,
        synths::MSG_80_HZ,
        synths::MSG_100_HZ,
        synths::MSG_150_HZ,
        synths::MSG_200_HZ,
        synths::MSG_300_HZ,
    ],
    hertz: &[50.0, 80.0, 100.0, 150.0, 200.0, 300.0],
    start: words::HZ_100,
};

/// The high shelf's steps, 10 kHz by default.
const HIGH_STEPS: FrequencySteps = FrequencySteps {
    words: &[
        words::KHZ_3,
        words::KHZ_5,
        words::KHZ_8,
        words::KHZ_10,
        words::KHZ_12,
        words::KHZ_16,
    ],
    shown: &[
        synths::MSG_3_KHZ,
        synths::MSG_5_KHZ,
        synths::MSG_8_KHZ,
        synths::MSG_10_KHZ,
        synths::MSG_12_KHZ,
        synths::MSG_16_KHZ,
    ],
    hertz: &[3_000.0, 5_000.0, 8_000.0, 10_000.0, 12_000.0, 16_000.0],
    start: words::KHZ_10,
};

/// The slopes, in decibels an octave: the gentle tone control's, the default, or a firm second-order shelf's.
const SLOPE_WORDS: [&str; 2] = [words::DB_6, words::DB_12];
const SLOPE_NAMES: [&str; 2] = [synths::MSG_6_DB, synths::MSG_12_DB];
const SLOPE_START: &str = words::DB_6;
/// The firm slope's word.
const FIRM_SLOPE: &str = words::DB_12;

const GAIN: Control = Control::Shelf {
    most: MOST_DECIBELS,
    steps_a_decibel: STEPS_A_DECIBEL,
};

pub static LOW_FREQ: Setting = Setting {
    shown: Some(texts::MSG_FREQ_SHOWN),
    ..Setting::new(
        names::LOW_FREQ,
        texts::MSG_LOW_FREQ_LABEL,
        LOW_STEPS.control(),
        Preset::Text(LOW_STEPS.start),
    )
};
pub static LOW_GAIN: Setting = Setting {
    shown: Some(texts::MSG_GAIN_SHOWN),
    ..Setting::new(
        names::LOW_GAIN,
        texts::MSG_LOW_GAIN_LABEL,
        GAIN,
        Preset::Whole(0),
    )
};
pub static LOW_SLOPE: Setting = Setting {
    shown: Some(texts::MSG_SLOPE_SHOWN),
    ..Setting::new(
        names::LOW_SLOPE,
        texts::MSG_LOW_SLOPE_LABEL,
        Control::choice(&SLOPE_WORDS, &SLOPE_NAMES),
        Preset::Text(SLOPE_START),
    )
};
pub static HIGH_FREQ: Setting = Setting {
    shown: Some(texts::MSG_FREQ_SHOWN),
    ..Setting::new(
        names::HIGH_FREQ,
        texts::MSG_HIGH_FREQ_LABEL,
        HIGH_STEPS.control(),
        Preset::Text(HIGH_STEPS.start),
    )
};
pub static HIGH_GAIN: Setting = Setting {
    shown: Some(texts::MSG_GAIN_SHOWN),
    ..Setting::new(
        names::HIGH_GAIN,
        texts::MSG_HIGH_GAIN_LABEL,
        GAIN,
        Preset::Whole(0),
    )
};
pub static HIGH_SLOPE: Setting = Setting {
    shown: Some(texts::MSG_SLOPE_SHOWN),
    ..Setting::new(
        names::HIGH_SLOPE,
        texts::MSG_HIGH_SLOPE_LABEL,
        Control::choice(&SLOPE_WORDS, &SLOPE_NAMES),
        Preset::Text(SLOPE_START),
    )
};

pub static SHELF_EQ: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &LOW_FREQ,
        &LOW_GAIN,
        &LOW_SLOPE,
        &HIGH_FREQ,
        &HIGH_GAIN,
        &HIGH_SLOPE,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: Some(texts::MSG_LOW_HEADING),
            items: &[
                LayoutItem::Setting(&LOW_FREQ),
                LayoutItem::Setting(&LOW_GAIN),
                LayoutItem::Setting(&LOW_SLOPE),
            ],
        },
        Column {
            heading: Some(texts::MSG_HIGH_HEADING),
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
