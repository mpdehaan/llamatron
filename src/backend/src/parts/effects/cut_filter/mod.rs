// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter: plain Butterworth filters with no character and no resonance, a low cut that takes away rumble and
//! a high cut that takes away treble past hearing, each at a common cut point and a slope of 12 or 24 dB an octave.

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

/// The low cut's steps, Off first, starting on 20 Hz to take away rumble.
const LOW_STEPS: FrequencySteps = FrequencySteps {
    words: &[
        spec::OFF,
        words::HZ_20,
        words::HZ_30,
        words::HZ_40,
        words::HZ_60,
        words::HZ_80,
        words::HZ_120,
    ],
    shown: &[
        synths::MSG_STEP_OFF,
        synths::MSG_20_HZ,
        synths::MSG_30_HZ,
        synths::MSG_40_HZ,
        synths::MSG_60_HZ,
        synths::MSG_80_HZ,
        synths::MSG_120_HZ,
    ],
    hertz: &[0.0, 20.0, 30.0, 40.0, 60.0, 80.0, 120.0],
    start: words::HZ_20,
};

/// The high cut's steps, Off first, then rising, starting on 20 kHz, past what is heard.
const HIGH_STEPS: FrequencySteps = FrequencySteps {
    words: &[
        spec::OFF,
        words::KHZ_10,
        words::KHZ_12,
        words::KHZ_14,
        words::KHZ_16,
        words::KHZ_18,
        words::KHZ_20,
    ],
    shown: &[
        synths::MSG_STEP_OFF,
        synths::MSG_10_KHZ,
        synths::MSG_12_KHZ,
        synths::MSG_14_KHZ,
        synths::MSG_16_KHZ,
        synths::MSG_18_KHZ,
        synths::MSG_20_KHZ,
    ],
    hertz: &[
        0.0, 10_000.0, 12_000.0, 14_000.0, 16_000.0, 18_000.0, 20_000.0,
    ],
    start: words::KHZ_20,
};

/// The slopes, in decibels an octave: one Butterworth pair of poles, or two.
const SLOPE_WORDS: [&str; 2] = [words::DB_12, words::DB_24];
const SLOPE_NAMES: [&str; 2] = [synths::MSG_12_DB, synths::MSG_24_DB];
/// The low cut starts on the steeper slope, for rumble, and the high cut on the gentler, so the top does not darken.
const LOW_SLOPE_START: &str = words::DB_24;
const HIGH_SLOPE_START: &str = words::DB_12;

pub static LOW_FREQ: Setting = Setting {
    shown: Some(texts::MSG_FREQ_SHOWN),
    ..Setting::new(
        names::LOW_FREQ,
        texts::MSG_LOW_FREQ_LABEL,
        LOW_STEPS.control(),
        Preset::Text(LOW_STEPS.start),
    )
};
pub static LOW_SLOPE: Setting = Setting {
    shown: Some(texts::MSG_SLOPE_SHOWN),
    ..Setting::new(
        names::LOW_SLOPE,
        texts::MSG_LOW_SLOPE_LABEL,
        Control::choice(&SLOPE_WORDS, &SLOPE_NAMES),
        Preset::Text(LOW_SLOPE_START),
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
pub static HIGH_SLOPE: Setting = Setting {
    shown: Some(texts::MSG_SLOPE_SHOWN),
    ..Setting::new(
        names::HIGH_SLOPE,
        texts::MSG_HIGH_SLOPE_LABEL,
        Control::choice(&SLOPE_WORDS, &SLOPE_NAMES),
        Preset::Text(HIGH_SLOPE_START),
    )
};

pub static CUT_FILTER: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[&LOW_FREQ, &LOW_SLOPE, &HIGH_FREQ, &HIGH_SLOPE],
    layout: Layout::Columns(&[
        Column {
            heading: Some(texts::MSG_LOW_HEADING),
            items: &[
                LayoutItem::Setting(&LOW_FREQ),
                LayoutItem::Setting(&LOW_SLOPE),
            ],
        },
        Column {
            heading: Some(texts::MSG_HIGH_HEADING),
            items: &[
                LayoutItem::Setting(&HIGH_FREQ),
                LayoutItem::Setting(&HIGH_SLOPE),
            ],
        },
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
