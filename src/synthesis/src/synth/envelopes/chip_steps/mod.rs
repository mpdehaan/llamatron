// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's envelope: sixteen steps of level, stepping up or down at its pace, or held.

mod settings;
mod sound;

use llamatron_core::editing::control::{Control, Gauge, Strides};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::Choice;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::marks;
use llamatron_strings::text::fill;

pub use self::settings::{ChipStepsEnvelope, StepDirection};
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::{keys, Layout, Offers, Part};

/// The Chip steps' loudest level, where it starts, and its slowest pace, at whose zero it holds its level.
const LOUDEST_LEVEL: i64 = 15;
const SLOWEST_PACE: i64 = 7;

pub static START_LEVEL: SettingDeclaration<Whole> = keys::bounded(
    spec::START_LEVEL,
    text::MSG_START_LEVEL,
    (0, LOUDEST_LEVEL),
    marks::MSG_LEVEL_SHOWN,
)
.starting(LOUDEST_LEVEL);
pub static LEVEL_PACE: SettingDeclaration<Whole> = SettingDeclaration::new(
    spec::LEVEL_PACE,
    text::MSG_LEVEL_PACE,
    Whole::between(0, SLOWEST_PACE),
)
.drawn(Control::Gauge(Gauge::even(Strides::ONES)))
.shown_as(Format::filled(marks::MSG_PACE_SHOWN, fill::NUMBER).with_zero(Some(spec::HELD)));
pub static LEVEL_DIRECTION: SettingDeclaration<Choice<StepDirection>> = SettingDeclaration::new(
    spec::LEVEL_DIRECTION,
    text::MSG_LEVEL_DIRECTION,
    Choice::named(text::MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES),
)
.starting(StepDirection::Down);

pub static CHIP_STEPS: Part = Part {
    name: spec::CHIP_STEPS,
    shown_name: text::MSG_CHIP_STEPS_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
