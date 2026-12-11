// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Pocket: the handheld chip's voices, a pulse of four duties with its sweep, a wave of its table, or its noise.

pub mod preset;
pub mod settings;
mod sound;

use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, synths};

use self::settings::WaveShape;
pub use self::sound::*;
use super::chip::{Duty, NoiseLength, SweepDirection};
use super::{text, ChipChannel};
use crate::constants::spec;
use crate::{declared, Layout, Part};

/// The sweep's slowest pace, at whose zero it holds the pitch; its largest step, and the step it starts on.
const SLOWEST_SWEEP_PACE: i64 = 7;
const LARGEST_SWEEP_STEP: i64 = 7;
const STARTING_SWEEP_STEP: i64 = 3;

pub static CHIP_VOICE: SettingDeclaration<ChoiceKind<ChipChannel>> = SettingDeclaration::new(
    spec::CHIP_VOICE,
    text::MSG_CHIP_VOICE,
    ChoiceKind::named(text::MSG_POCKET_CHIP_VOICE_NAMES),
)
.defaulting_to(ChipChannel::Pulse);
pub static DUTY: SettingDeclaration<ChoiceKind<Duty>> =
    SettingDeclaration::new(spec::DUTY, text::MSG_DUTY, ChoiceKind::named(text::MSG_DUTY_NAMES))
        .defaulting_to(Duty::Quarter);
pub static WAVE_SHAPE: SettingDeclaration<ChoiceKind<WaveShape>> = SettingDeclaration::new(
    spec::WAVE_SHAPE,
    text::MSG_WAVE_SHAPE,
    ChoiceKind::named(text::MSG_POCKET_WAVE_SHAPE_NAMES),
)
.defaulting_to(WaveShape::Triangle);
pub static NOISE: SettingDeclaration<ChoiceKind<NoiseLength>> =
    SettingDeclaration::new(spec::NOISE, text::MSG_NOISE, ChoiceKind::named(text::MSG_NOISE_NAMES))
        .defaulting_to(NoiseLength::Long);
pub static SWEEP_PACE: SettingDeclaration<WholeKind> = declared::bounded(
    spec::SWEEP_PACE,
    text::MSG_SWEEP_PACE,
    (0, SLOWEST_SWEEP_PACE),
    marks::MSG_PACE_SHOWN,
)
.shown_as(Format::filled(marks::MSG_PACE_SHOWN, fill::NUMBER).with_zero(Some(spec::HELD)));
pub static SWEEP_DIRECTION: SettingDeclaration<ChoiceKind<SweepDirection>> =
    SettingDeclaration::new(
        spec::SWEEP_DIRECTION,
        text::MSG_SWEEP_DIRECTION,
        ChoiceKind::named(text::MSG_SWEEP_DIRECTION_NAMES),
    )
    .defaulting_to(SweepDirection::Down);
pub static SWEEP_STEP: SettingDeclaration<WholeKind> = declared::bounded(
    spec::SWEEP_STEP,
    text::MSG_SWEEP_STEP,
    (1, LARGEST_SWEEP_STEP),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(STARTING_SWEEP_STEP);

pub static POCKET: Part = Part {
    name: spec::POCKET,
    shown_name: text::MSG_POCKET_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
