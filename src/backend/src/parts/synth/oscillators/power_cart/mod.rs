// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! PowerCart: one voice of the 1983 home console's sound chip, its pulse, its triangle or its noise.

mod sound;
pub mod texts;

use llamatron_names::{file_format, spec};
use llamatron_strings::{marks, synths};

pub use self::sound::*;
use super::{texts as shared, DETUNE, FINE};
use crate::parts::{
    Column, Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, Unhook,
};

pub static VOICE: Setting = Setting::new(
    spec::CHIP_VOICE,
    texts::MSG_VOICE,
    Control::choice(
        &[spec::PULSE, spec::TRIANGLE, spec::NOISE],
        &texts::MSG_VOICE_NAMES,
    ),
    Preset::Text(spec::PULSE),
);
pub static DUTY: Setting = Setting::new(
    spec::DUTY,
    shared::MSG_DUTY,
    Control::choice(
        &[
            file_format::Duty::EIGHTH,
            file_format::Duty::QUARTER,
            file_format::Duty::HALF,
            file_format::Duty::THREE_QUARTERS,
        ],
        &shared::MSG_POCKET_DUTY_NAMES,
    ),
    Preset::Text(file_format::Duty::QUARTER),
);
pub static NOISE: Setting = Setting::new(
    spec::NOISE,
    shared::MSG_NOISE,
    Control::choice(&[spec::LONG, spec::SHORT], &shared::MSG_POCKET_NOISE_NAMES),
    Preset::Text(spec::LONG),
);
pub static PACE: Setting = Setting::new(
    spec::SWEEP_PACE,
    texts::MSG_PACE,
    Control::Bounded {
        lowest: 0,
        highest: 8,
        unit: marks::MSG_PACE_SHOWN,
        zero: Some(file_format::ReadyBar::HELD),
    },
    Preset::Whole(0),
);
pub static DIRECTION: Setting = Setting::new(
    spec::SWEEP_DIRECTION,
    texts::MSG_DIRECTION,
    Control::choice(
        &[
            file_format::ChipDirection::DOWN,
            file_format::ChipDirection::UP,
        ],
        &shared::MSG_POCKET_SWEEP_DIRECTION_NAMES,
    ),
    Preset::Text(file_format::ChipDirection::DOWN),
);
pub static STEP: Setting = Setting::new(
    spec::SWEEP_STEP,
    texts::MSG_STEP,
    Control::bounded(1, 7, synths::MSG_NUMBER_SHOWN),
    Preset::Whole(3),
);
pub static CHANNEL: Setting = Setting::new(
    spec::CHANNEL,
    texts::MSG_CHANNEL,
    Control::choice(&[spec::FIRST, spec::SECOND], &texts::MSG_CHANNEL_NAMES),
    Preset::Text(spec::FIRST),
);
pub static CHIP_TUNING: Setting = Setting::on(spec::CHIP_TUNING, texts::MSG_CHIP_TUNING);
pub static CONSOLE_TONE: Setting = Setting::on(spec::CONSOLE_TONE, texts::MSG_CONSOLE_TONE);

const ON_PULSE: Condition = Condition::Is(spec::CHIP_VOICE, spec::PULSE);
const ON_TRIANGLE: Condition = Condition::Is(spec::CHIP_VOICE, spec::TRIANGLE);
const ON_NOISE: Condition = Condition::Is(spec::CHIP_VOICE, spec::NOISE);

pub static POWER_CART: Part = Part {
    name: spec::POWER_CART,
    shown_name: texts::MSG_POWER_CART_NAME,
    settings: &[
        &VOICE,
        &DUTY,
        &NOISE,
        &PACE,
        &DIRECTION,
        &STEP,
        &CHANNEL,
        &CHIP_TUNING,
        &CONSOLE_TONE,
        &DETUNE,
        &FINE,
    ],
    layout: Layout::Columns(&[
        Column {
            heading: Some(texts::MSG_CHIP_HEADING),
            items: &[
                LayoutItem::Setting(&VOICE),
                LayoutItem::When(ON_PULSE, &DUTY),
                LayoutItem::When(ON_NOISE, &NOISE),
                LayoutItem::Setting(&CHIP_TUNING),
                LayoutItem::Setting(&CONSOLE_TONE),
                LayoutItem::Setting(&DETUNE),
                LayoutItem::Setting(&FINE),
            ],
        },
        Column {
            heading: Some(texts::MSG_SWEEP_HEADING),
            items: &[
                LayoutItem::When(ON_PULSE, &PACE),
                LayoutItem::When(ON_PULSE, &DIRECTION),
                LayoutItem::When(ON_PULSE, &STEP),
                LayoutItem::When(ON_PULSE, &CHANNEL),
            ],
        },
    ]),
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    changes: &[],
    offers: Offers {
        sources: &[spec::OSC],
        destinations: &[spec::PITCH, spec::DETUNE, spec::FINE],
    },
    // The chip's triangle has no volume, so the note's gate opens the Amp.
    unhooks: &[Unhook::when(spec::DISCONNECT_AMP, ON_TRIANGLE)],
};
