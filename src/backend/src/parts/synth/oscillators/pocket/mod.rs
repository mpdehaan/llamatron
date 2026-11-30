// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pocket: the handheld chip's voices, a pulse of four duties with its sweep, a wave of its table, or its noise.

mod sound;

use llamatron_names::{file_format, spec};
use llamatron_strings::{marks, synths};

pub use self::sound::*;
use super::texts;
use super::{DETUNE, FINE};
use crate::parts::{Control, Layout, Part, Preset, Read, Setting};

pub static CHIP_VOICE: Setting = Setting {
    key: spec::CHIP_VOICE,
    label: texts::MSG_CHIP_VOICE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::PULSE, spec::WAVE, spec::NOISE],
        names: &texts::MSG_POCKET_CHIP_VOICE_NAMES,
    },
    default: Preset::Text(spec::PULSE),
    read: Read::AsWritten,
};
pub static DUTY: Setting = Setting {
    key: spec::DUTY,
    label: texts::MSG_DUTY,
    shown: None,
    control: Control::Choice {
        choices: &[
            file_format::Duty::EIGHTH,
            file_format::Duty::QUARTER,
            file_format::Duty::HALF,
            file_format::Duty::THREE_QUARTERS,
        ],
        names: &texts::MSG_POCKET_DUTY_NAMES,
    },
    default: Preset::Text(file_format::Duty::QUARTER),
    read: Read::AsWritten,
};
pub static WAVE_SHAPE: Setting = Setting {
    key: spec::WAVE_SHAPE,
    label: texts::MSG_WAVE_SHAPE,
    shown: None,
    control: Control::Choice {
        choices: &[
            spec::TRIANGLE,
            spec::SAW,
            spec::SQUARE,
            spec::SINE,
            spec::ORGAN,
        ],
        names: &texts::MSG_POCKET_WAVE_SHAPE_NAMES,
    },
    default: Preset::Text(spec::TRIANGLE),
    read: Read::AsWritten,
};
pub static NOISE: Setting = Setting {
    key: spec::NOISE,
    label: texts::MSG_NOISE,
    shown: None,
    control: Control::Choice {
        choices: &[spec::LONG, spec::SHORT],
        names: &texts::MSG_POCKET_NOISE_NAMES,
    },
    default: Preset::Text(spec::LONG),
    read: Read::AsWritten,
};
pub static SWEEP_PACE: Setting = Setting {
    key: spec::SWEEP_PACE,
    label: texts::MSG_SWEEP_PACE,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 7,
        unit: marks::MSG_PACE_SHOWN,
        zero: Some(file_format::ReadyBar::HELD),
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static SWEEP_DIRECTION: Setting = Setting {
    key: spec::SWEEP_DIRECTION,
    label: texts::MSG_SWEEP_DIRECTION,
    shown: None,
    control: Control::Choice {
        choices: &[
            file_format::ChipDirection::DOWN,
            file_format::ChipDirection::UP,
        ],
        names: &texts::MSG_POCKET_SWEEP_DIRECTION_NAMES,
    },
    default: Preset::Text(file_format::ChipDirection::DOWN),
    read: Read::AsWritten,
};
pub static SWEEP_STEP: Setting = Setting {
    key: spec::SWEEP_STEP,
    label: texts::MSG_SWEEP_STEP,
    shown: None,
    control: Control::Bounded {
        lowest: 1,
        highest: 7,
        unit: synths::MSG_NUMBER_SHOWN,
        zero: None,
    },
    default: Preset::Whole(3),
    read: Read::AsWritten,
};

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
