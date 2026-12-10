// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pocket: the handheld chip's voices, a pulse of four duties with its sweep, a wave of its table, or its noise.

pub mod preset;
mod sound;

use llamatron_strings::{marks, synths};

pub use self::sound::*;
use super::{text, DETUNE, FINE};
use crate::constants::{file_format, spec};
use crate::{Control, Layout, Part, Preset, Setting};

pub static CHIP_VOICE: Setting = Setting::new(
    spec::CHIP_VOICE,
    text::MSG_CHIP_VOICE,
    Control::choice(&[spec::PULSE, spec::WAVE, spec::NOISE], &text::MSG_POCKET_CHIP_VOICE_NAMES),
    Preset::Text(spec::PULSE),
);
pub static DUTY: Setting = Setting::new(
    spec::DUTY,
    text::MSG_DUTY,
    Control::choice(
        &[
            file_format::Duty::EIGHTH,
            file_format::Duty::QUARTER,
            file_format::Duty::HALF,
            file_format::Duty::THREE_QUARTERS,
        ],
        &text::MSG_POCKET_DUTY_NAMES,
    ),
    Preset::Text(file_format::Duty::QUARTER),
);
pub static WAVE_SHAPE: Setting = Setting::new(
    spec::WAVE_SHAPE,
    text::MSG_WAVE_SHAPE,
    Control::choice(
        &[spec::TRIANGLE, spec::SAW, spec::SQUARE, spec::SINE, spec::ORGAN],
        &text::MSG_POCKET_WAVE_SHAPE_NAMES,
    ),
    Preset::Text(spec::TRIANGLE),
);
pub static NOISE: Setting = Setting::new(
    spec::NOISE,
    text::MSG_NOISE,
    Control::choice(&[spec::LONG, spec::SHORT], &text::MSG_POCKET_NOISE_NAMES),
    Preset::Text(spec::LONG),
);
pub static SWEEP_PACE: Setting = Setting::new(
    spec::SWEEP_PACE,
    text::MSG_SWEEP_PACE,
    Control::Bounded { lowest: 0, highest: 7, unit: marks::MSG_PACE_SHOWN, zero: Some(spec::HELD) },
    Preset::Whole(0),
);
pub static SWEEP_DIRECTION: Setting = Setting::new(
    spec::SWEEP_DIRECTION,
    text::MSG_SWEEP_DIRECTION,
    Control::choice(
        &[file_format::ChipDirection::DOWN, file_format::ChipDirection::UP],
        &text::MSG_POCKET_SWEEP_DIRECTION_NAMES,
    ),
    Preset::Text(file_format::ChipDirection::DOWN),
);
pub static SWEEP_STEP: Setting = Setting::new(
    spec::SWEEP_STEP,
    text::MSG_SWEEP_STEP,
    Control::bounded(1, 7, synths::MSG_NUMBER_SHOWN),
    Preset::Whole(3),
);

pub static POCKET: Part = Part {
    name: spec::POCKET,
    shown_name: text::MSG_POCKET_NAME,
    settings: &[
        &CHIP_VOICE,
        &DUTY,
        &WAVE_SHAPE,
        &NOISE,
        &SWEEP_PACE,
        &SWEEP_DIRECTION,
        &SWEEP_STEP,
        &DETUNE,
        &FINE,
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
