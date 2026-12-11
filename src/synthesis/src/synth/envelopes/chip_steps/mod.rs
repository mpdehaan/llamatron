// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's envelope: sixteen steps of level, stepping up or down at its pace, or held.

mod settings;
mod sound;

use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::marks;
use llamatron_strings::text::fill;

pub use self::settings::{ChipStepDirection, ChipStepsEnvelope};
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::{declared, Layout, MatrixOffers, Part};

/// The Chip steps' loudest level, where it starts, and its slowest pace, at whose zero it holds its level.
const LOUDEST_LEVEL: i64 = 15;
const SLOWEST_PACE: i64 = 7;

pub static START_LEVEL: SettingDeclaration<WholeKind> = declared::bounded(
    spec::START_LEVEL,
    text::MSG_START_LEVEL,
    (0, LOUDEST_LEVEL),
    marks::MSG_LEVEL_SHOWN,
)
.defaulting_to(LOUDEST_LEVEL);
pub static LEVEL_PACE: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    spec::LEVEL_PACE,
    text::MSG_LEVEL_PACE,
    WholeKind::between(0, SLOWEST_PACE),
)
.drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
.shown_as(Format::filled(marks::MSG_PACE_SHOWN, fill::NUMBER).with_zero(Some(spec::HELD)));
pub static LEVEL_DIRECTION: SettingDeclaration<ChoiceKind<ChipStepDirection>> =
    SettingDeclaration::new(
        spec::LEVEL_DIRECTION,
        text::MSG_LEVEL_DIRECTION,
        ChoiceKind::named(text::MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES),
    )
    .defaulting_to(ChipStepDirection::Down);

pub static CHIP_STEPS: Part = Part {
    name: spec::CHIP_STEPS,
    shown_name: text::MSG_CHIP_STEPS_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
