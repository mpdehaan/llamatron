// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rotary: a speaker cabinet with a turning horn and a turning drum, heard by two microphones.

pub mod names;
mod sound;
pub mod texts;

use llamatron_names::spec;
use llamatron_strings::{marks, synths};

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting, Zone, KNOB_TOP};

pub static SPEED: Setting = Setting {
    shown: Some(texts::MSG_SPEED_SHOWN),
    ..Setting::new(
        names::SPEED,
        texts::MSG_SPEED_LABEL,
        Control::Zoned {
            highest: names::FAST,
            zones: &[
                Zone::from(names::STOP, texts::MSG_STOP_SHOWN),
                Zone::from(names::SLOW, texts::MSG_SLOW_SHOWN),
                Zone::from(names::FAST, texts::MSG_FAST_SHOWN),
            ],
        },
        Preset::Whole(names::SLOW),
    )
};
pub static VOLUME: Setting = Setting {
    shown: Some(texts::MSG_VOLUME_SHOWN),
    ..Setting::new(
        names::VOLUME,
        texts::MSG_VOLUME_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(2),
    )
};
pub static DISTANCE: Setting = Setting {
    shown: Some(texts::MSG_DISTANCE_SHOWN),
    ..Setting::new(
        names::DISTANCE,
        texts::MSG_DISTANCE_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(4),
    )
};
pub static WIDTH: Setting = Setting {
    shown: Some(texts::MSG_WIDTH_SHOWN),
    ..Setting::new(
        names::WIDTH,
        texts::MSG_WIDTH_LABEL,
        Control::bounded(0, KNOB_TOP, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(7),
    )
};
pub static BALANCE: Setting = Setting {
    shown: Some(texts::MSG_BALANCE_SHOWN),
    ..Setting::new(
        names::BALANCE,
        texts::MSG_BALANCE_LABEL,
        Control::bounded(-KNOB_TOP, KNOB_TOP, marks::MSG_SIGNED_NUMBER_SHOWN),
        Preset::Whole(0),
    )
};

pub static ROTARY: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[&SPEED, &VOLUME, &DISTANCE, &WIDTH, &BALANCE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers {
        sources: &[],
        destinations: &[spec::BLOCK_SPEED],
    },
    unhooks: &[],
};
