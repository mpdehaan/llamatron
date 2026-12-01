// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's envelope: sixteen steps of level, stepping up or down at its pace, or held.

mod sound;

use llamatron_names::{file_format, spec};
use llamatron_strings::marks;

pub use self::sound::*;
use super::texts;
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting};

pub static START_LEVEL: Setting = Setting::new(
    spec::START_LEVEL,
    texts::MSG_START_LEVEL,
    Control::bounded(0, 15, marks::MSG_LEVEL_SHOWN),
    Preset::Whole(15),
);
pub static LEVEL_PACE: Setting = Setting::new(
    spec::LEVEL_PACE,
    texts::MSG_LEVEL_PACE,
    Control::Bounded {
        lowest: 0,
        highest: 7,
        unit: marks::MSG_PACE_SHOWN,
        zero: Some(file_format::ReadyBar::HELD),
    },
    Preset::Whole(0),
);
pub static LEVEL_DIRECTION: Setting = Setting::new(
    spec::LEVEL_DIRECTION,
    texts::MSG_LEVEL_DIRECTION,
    Control::choice(
        &[
            file_format::ChipDirection::DOWN,
            file_format::ChipDirection::UP,
        ],
        &texts::MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES,
    ),
    Preset::Text(file_format::ChipDirection::DOWN),
);

pub static CHIP_STEPS: Part = Part {
    name: spec::CHIP_STEPS,
    shown_name: texts::MSG_CHIP_STEPS_NAME,
    settings: &[&START_LEVEL, &LEVEL_PACE, &LEVEL_DIRECTION],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
