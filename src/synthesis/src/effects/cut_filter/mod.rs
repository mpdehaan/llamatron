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

pub use self::settings::CutFilterEffect;
pub use self::sound::*;
use crate::effects::frequency_steps::{FrequencySteps, OFF_HERTZ};
use crate::{Column, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, StepFormat};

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

pub static LOW_FREQ: Setting = Setting {
    shown: Some(text::MSG_FREQ_SHOWN),
    ..Setting::new(
        constants::LOW_FREQ,
        text::MSG_LOW_FREQ_LABEL,
        LOW_STEPS.control(),
        Preset::Whole(LOW_STEPS.start),
    )
};
pub static LOW_SLOPE: Setting = Setting {
    shown: Some(text::MSG_SLOPE_SHOWN),
    ..Setting::new(
        constants::LOW_SLOPE,
        text::MSG_LOW_SLOPE_LABEL,
        Control::Steps { values: &SLOPES, format: StepFormat::Slope },
        Preset::Whole(LOW_SLOPE_START),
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
pub static HIGH_SLOPE: Setting = Setting {
    shown: Some(text::MSG_SLOPE_SHOWN),
    ..Setting::new(
        constants::HIGH_SLOPE,
        text::MSG_HIGH_SLOPE_LABEL,
        Control::Steps { values: &SLOPES, format: StepFormat::Slope },
        Preset::Whole(HIGH_SLOPE_START),
    )
};

pub static CUT_FILTER: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[&LOW_FREQ, &LOW_SLOPE, &HIGH_FREQ, &HIGH_SLOPE],
    layout: Layout::Columns(&[
        Column {
            heading: Some(text::MSG_LOW_HEADING),
            items: &[LayoutItem::Setting(&LOW_FREQ), LayoutItem::Setting(&LOW_SLOPE)],
        },
        Column {
            heading: Some(text::MSG_HIGH_HEADING),
            items: &[LayoutItem::Setting(&HIGH_FREQ), LayoutItem::Setting(&HIGH_SLOPE)],
        },
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
