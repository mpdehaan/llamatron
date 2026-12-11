// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! PowerCart: one voice of the 1983 home console's sound chip, its pulse, its triangle or its noise.

pub mod settings;
mod sound;
pub mod text;

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{marks, synths};

use self::settings::{CartChannel, Channel};
pub use self::sound::*;
use super::chip::{Duty, NoiseLength, SweepDirection};
use super::{text as shared, DETUNE, FINE};
use crate::constants::{file_format, spec};
use crate::{Condition, Control, Disconnection, Layout, MatrixOffers, Part, Preset, Setting};

pub static VOICE: Setting = Setting::new(
    spec::CHIP_VOICE,
    text::MSG_VOICE,
    Control::choice(CartChannel::WORDS, &text::MSG_VOICE_NAMES),
    Preset::Text(spec::PULSE),
);
pub static DUTY: Setting = Setting::new(
    spec::DUTY,
    shared::MSG_DUTY,
    Control::choice(Duty::WORDS, &shared::MSG_POCKET_DUTY_NAMES),
    Preset::Text(file_format::DutyWords::QUARTER),
);
pub static NOISE: Setting = Setting::new(
    spec::NOISE,
    shared::MSG_NOISE,
    Control::choice(NoiseLength::WORDS, &shared::MSG_POCKET_NOISE_NAMES),
    Preset::Text(spec::LONG),
);
pub static PACE: Setting = Setting::new(
    spec::SWEEP_PACE,
    text::MSG_PACE,
    Control::Bounded { lowest: 0, highest: 8, unit: marks::MSG_PACE_SHOWN, zero: Some(spec::HELD) },
    Preset::Whole(0),
);
pub static DIRECTION: Setting = Setting::new(
    spec::SWEEP_DIRECTION,
    text::MSG_DIRECTION,
    Control::choice(SweepDirection::WORDS, &shared::MSG_POCKET_SWEEP_DIRECTION_NAMES),
    Preset::Text(file_format::ChipDirection::DOWN),
);
pub static STEP: Setting = Setting::new(
    spec::SWEEP_STEP,
    text::MSG_STEP,
    Control::bounded(1, 7, synths::MSG_NUMBER_SHOWN),
    Preset::Whole(3),
);
pub static CHANNEL: Setting = Setting::new(
    spec::CHANNEL,
    text::MSG_CHANNEL,
    Control::choice(Channel::WORDS, &text::MSG_CHANNEL_NAMES),
    Preset::Text(spec::FIRST),
);
pub static CHIP_TUNING: Setting = Setting::on(spec::CHIP_TUNING, text::MSG_CHIP_TUNING);
pub static CONSOLE_TONE: Setting = Setting::on(spec::CONSOLE_TONE, text::MSG_CONSOLE_TONE);

const ON_TRIANGLE: Condition = Condition::Is(spec::CHIP_VOICE, spec::TRIANGLE);

pub static POWER_CART: Part = Part {
    name: spec::POWER_CART,
    shown_name: text::MSG_POWER_CART_NAME,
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
    layout: Layout::Object,
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[spec::PITCH, spec::DETUNE, spec::FINE],
    },
    unhooks: &[Disconnection::when(spec::DISCONNECT_AMP, ON_TRIANGLE)],
};
