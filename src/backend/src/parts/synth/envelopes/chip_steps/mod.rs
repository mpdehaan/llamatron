// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The handheld chip's envelope: sixteen steps of level, stepping up or down at its pace, or held.

mod sound;

use llamatron_names::{file_format, spec};

pub use self::sound::*;
use super::texts;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

pub static START_LEVEL: Setting = Setting {
    key: spec::START_LEVEL,
    label: texts::MSG_START_LEVEL,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 15,
        unit: texts::MSG_CHIP_STEPS_START_LEVEL_UNIT,
        zero: None,
    },
    default: Preset::Whole(15),
    read: Read::AsWritten,
};
pub static LEVEL_PACE: Setting = Setting {
    key: spec::LEVEL_PACE,
    label: texts::MSG_LEVEL_PACE,
    shown: None,
    control: Control::Bounded {
        lowest: 0,
        highest: 7,
        unit: texts::MSG_CHIP_STEPS_LEVEL_PACE_UNIT,
        zero: Some(file_format::ReadyBar::HELD),
    },
    default: Preset::Whole(0),
    read: Read::AsWritten,
};
pub static LEVEL_DIRECTION: Setting = Setting {
    key: spec::LEVEL_DIRECTION,
    label: texts::MSG_LEVEL_DIRECTION,
    shown: None,
    control: Control::Choice {
        choices: &[
            file_format::ChipDirection::DOWN,
            file_format::ChipDirection::UP,
        ],
        names: &texts::MSG_CHIP_STEPS_LEVEL_DIRECTION_NAMES,
    },
    default: Preset::Text(file_format::ChipDirection::DOWN),
    read: Read::AsWritten,
};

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
