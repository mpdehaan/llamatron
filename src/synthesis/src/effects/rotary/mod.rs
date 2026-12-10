// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rotary: a speaker cabinet with a turning horn and a turning drum, heard by two microphones.

pub mod constants;
mod settings;
mod sound;
pub mod text;

use llamatron_core::editing::format::Zone;
use llamatron_strings::synths;

pub use self::settings::RotaryEffect;
pub use self::sound::*;
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Read, Setting, FULL_PERCENT};

pub static SPEED: Setting = Setting {
    shown: Some(text::MSG_SPEED_SHOWN),
    ..Setting::new(
        constants::SPEED,
        text::MSG_SPEED_LABEL,
        Control::Zoned {
            highest: constants::FAST,
            zones: &[
                Zone::from(constants::STOP, text::MSG_STOP_SHOWN),
                Zone::from(constants::SLOW, text::MSG_SLOW_SHOWN),
                Zone::from(constants::FAST, text::MSG_FAST_SHOWN),
            ],
        },
        Preset::Whole(constants::SLOW),
    )
};
pub static DRIVE: Setting = Setting {
    shown: Some(text::MSG_DRIVE_SHOWN),
    ..Setting::percent(constants::DRIVE, text::MSG_DRIVE_LABEL, 20)
};
pub static DISTANCE: Setting = Setting {
    shown: Some(text::MSG_DISTANCE_SHOWN),
    ..Setting::percent(constants::DISTANCE, text::MSG_DISTANCE_LABEL, 40)
};
pub static WIDTH: Setting = Setting {
    shown: Some(text::MSG_WIDTH_SHOWN),
    ..Setting::percent(constants::WIDTH, text::MSG_WIDTH_LABEL, 70)
};
pub static BALANCE: Setting = Setting {
    shown: Some(text::MSG_BALANCE_SHOWN),
    read: Read::Fraction,
    ..Setting::new(
        constants::BALANCE,
        text::MSG_BALANCE_LABEL,
        Control::bounded(-FULL_PERCENT, FULL_PERCENT, synths::MSG_SIGNED_PERCENT_SHOWN),
        Preset::Whole(0),
    )
};

/// What the drum's speed does, in the order the choices show.
const DRUM_SPEEDS: [&str; 3] =
    [constants::WITH_HORN, constants::DRUM_SLOW, constants::DRUM_STOPPED];
pub static DRUM_SPEED: Setting = Setting {
    shown: Some(text::MSG_DRUM_SPEED_SHOWN),
    ..Setting::new(
        constants::DRUM_SPEED,
        text::MSG_DRUM_SPEED_LABEL,
        Control::named(&DRUM_SPEEDS, text::MSG_DRUM_SPEED_NAMES),
        Preset::Text(constants::WITH_HORN),
    )
};
/// How quickly the rotors change speed: at its middle the cabinet's own times, quicker above, slower below.
pub static ACCELERATION: Setting = Setting {
    shown: Some(text::MSG_ACCELERATION_SHOWN),
    ..Setting::percent(constants::ACCELERATION, text::MSG_ACCELERATION_LABEL, 50)
};

pub static ROTARY: Part = Part {
    name: spec::ROTARY,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[&SPEED, &DRUM_SPEED, &ACCELERATION, &DRIVE, &DISTANCE, &WIDTH, &BALANCE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers { sources: &[], destinations: &[spec::BLOCK_SPEED] },
    unhooks: &[],
};
