// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pocket: the handheld chip's voices, a pulse of four duties with its sweep, a wave of its table, or its noise.

mod sound;

use llamatron_names::{file_format, spec};
use llamatron_strings::{marks, synths};

pub use self::sound::*;
use super::{texts, DETUNE, FINE};
use crate::parts::{Control, Layout, Part, Preset, Setting};

pub static CHIP_VOICE: Setting = Setting::new(
    spec::CHIP_VOICE,
    texts::MSG_CHIP_VOICE,
    Control::choice(
        &[spec::PULSE, spec::WAVE, spec::NOISE],
        &texts::MSG_POCKET_CHIP_VOICE_NAMES,
    ),
    Preset::Text(spec::PULSE),
);
pub static DUTY: Setting = Setting::new(
    spec::DUTY,
    texts::MSG_DUTY,
    Control::choice(
        &[
            file_format::Duty::EIGHTH,
            file_format::Duty::QUARTER,
            file_format::Duty::HALF,
            file_format::Duty::THREE_QUARTERS,
        ],
        &texts::MSG_POCKET_DUTY_NAMES,
    ),
    Preset::Text(file_format::Duty::QUARTER),
);
pub static WAVE_SHAPE: Setting = Setting::new(
    spec::WAVE_SHAPE,
    texts::MSG_WAVE_SHAPE,
    Control::choice(
        &[
            spec::TRIANGLE,
            spec::SAW,
            spec::SQUARE,
            spec::SINE,
            spec::ORGAN,
        ],
        &texts::MSG_POCKET_WAVE_SHAPE_NAMES,
    ),
    Preset::Text(spec::TRIANGLE),
);
pub static NOISE: Setting = Setting::new(
    spec::NOISE,
    texts::MSG_NOISE,
    Control::choice(&[spec::LONG, spec::SHORT], &texts::MSG_POCKET_NOISE_NAMES),
    Preset::Text(spec::LONG),
);
pub static SWEEP_PACE: Setting = Setting::new(
    spec::SWEEP_PACE,
    texts::MSG_SWEEP_PACE,
    Control::Bounded {
        lowest: 0,
        highest: 7,
        unit: marks::MSG_PACE_SHOWN,
        zero: Some(file_format::ReadyBar::HELD),
    },
    Preset::Whole(0),
);
pub static SWEEP_DIRECTION: Setting = Setting::new(
    spec::SWEEP_DIRECTION,
    texts::MSG_SWEEP_DIRECTION,
    Control::choice(
        &[
            file_format::ChipDirection::DOWN,
            file_format::ChipDirection::UP,
        ],
        &texts::MSG_POCKET_SWEEP_DIRECTION_NAMES,
    ),
    Preset::Text(file_format::ChipDirection::DOWN),
);
pub static SWEEP_STEP: Setting = Setting::new(
    spec::SWEEP_STEP,
    texts::MSG_SWEEP_STEP,
    Control::bounded(1, 7, synths::MSG_NUMBER_SHOWN),
    Preset::Whole(3),
);

pub static POCKET: Part = Part {
    name: spec::POCKET,
    shown_name: texts::MSG_POCKET_NAME,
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
