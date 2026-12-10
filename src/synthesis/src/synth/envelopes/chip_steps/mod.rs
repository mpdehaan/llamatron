// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's envelope: sixteen steps of level, stepping up or down at its pace, or held.

mod settings;
mod sound;

use llamatron_strings::marks;

pub use self::settings::ChipStepsEnvelope;
pub use self::sound::*;
use super::text;
use crate::constants::file_format::ChipDirection;
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Setting};

pub static START_LEVEL: Setting = Setting::new(
    spec::START_LEVEL,
    text::MSG_START_LEVEL,
    Control::bounded(0, 15, marks::MSG_LEVEL_SHOWN),
    Preset::Whole(15),
);
pub static LEVEL_PACE: Setting = Setting::new(
    spec::LEVEL_PACE,
    text::MSG_LEVEL_PACE,
    Control::Bounded { lowest: 0, highest: 7, unit: marks::MSG_PACE_SHOWN, zero: Some(spec::HELD) },
    Preset::Whole(0),
);
pub static LEVEL_DIRECTION: Setting = Setting::new(
    spec::LEVEL_DIRECTION,
    text::MSG_LEVEL_DIRECTION,
    Control::choice(
        &[ChipDirection::DOWN, ChipDirection::UP],
        &text::MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES,
    ),
    Preset::Text(ChipDirection::DOWN),
);

pub static CHIP_STEPS: Part = Part {
    name: spec::CHIP_STEPS,
    shown_name: text::MSG_CHIP_STEPS_NAME,
    settings: &[&START_LEVEL, &LEVEL_PACE, &LEVEL_DIRECTION],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
