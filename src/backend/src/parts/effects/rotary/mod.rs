// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rotary: a speaker cabinet with a turning horn and a turning drum, heard by two microphones.

pub mod names;
mod sound;
pub mod texts;

use llamatron_names::spec;
use llamatron_strings::synths;

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting, Zone, FULL_PERCENT};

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
    ..Setting::percent(names::VOLUME, texts::MSG_VOLUME_LABEL, 20)
};
pub static DISTANCE: Setting = Setting {
    shown: Some(texts::MSG_DISTANCE_SHOWN),
    ..Setting::percent(names::DISTANCE, texts::MSG_DISTANCE_LABEL, 40)
};
pub static WIDTH: Setting = Setting {
    shown: Some(texts::MSG_WIDTH_SHOWN),
    ..Setting::percent(names::WIDTH, texts::MSG_WIDTH_LABEL, 70)
};
pub static BALANCE: Setting = Setting {
    shown: Some(texts::MSG_BALANCE_SHOWN),
    read: Read::Fraction,
    ..Setting::new(
        names::BALANCE,
        texts::MSG_BALANCE_LABEL,
        Control::bounded(
            -FULL_PERCENT,
            FULL_PERCENT,
            synths::MSG_SIGNED_PERCENT_SHOWN,
        ),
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
