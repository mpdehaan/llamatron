// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snail: slow chaotic circuits, two weighted against each other, A and B, whose paths wander over seconds to an
//! hour, each lane's speed about how long one trip of it from side to side takes.

mod sound;

use llamatron_strings::synths;

pub use self::sound::*;
use super::{constants, text, ON};
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Read, Setting};

/// How far either way a weighting reaches, in percent.
const WEIGHTING_REACH: i64 = 100;

pub static SLOW: Setting = Setting {
    shown: Some(text::MSG_SHORT_SLOW),
    read: Read::Fraction,
    ..Setting::new(
        spec::SLOW,
        text::MSG_SLOW,
        Control::Scaled {
            lowest: -WEIGHTING_REACH,
            highest: WEIGHTING_REACH,
            unit: synths::MSG_SIGNED_PERCENT_SHOWN,
            divisor: 1,
        },
        Preset::Whole(0),
    )
};
pub static SLOWER: Setting = Setting {
    shown: Some(text::MSG_SHORT_SLOWER),
    read: Read::Fraction,
    ..Setting::new(
        spec::SLOWER,
        text::MSG_SLOWER,
        Control::Scaled {
            lowest: -WEIGHTING_REACH,
            highest: WEIGHTING_REACH,
            unit: synths::MSG_SIGNED_PERCENT_SHOWN,
            divisor: 1,
        },
        Preset::Whole(0),
    )
};
/// Slow's speed in seconds.
pub static SLOW_SPEED: Setting = Setting {
    shown: Some(text::MSG_SHORT_SLOW_SPEED),
    ..Setting::new(
        spec::SLOW_SPEED,
        text::MSG_SLOW_SPEED,
        Control::Scaled { lowest: 5, highest: 60, unit: text::MSG_SECONDS, divisor: 1 },
        Preset::Whole(30),
    )
};
/// Slower's speed in tenths of a minute.
pub static SLOWER_SPEED: Setting = Setting {
    shown: Some(text::MSG_SHORT_SLOWER_SPEED),
    ..Setting::new(
        spec::SLOWER_SPEED,
        text::MSG_SLOWER_SPEED,
        Control::Scaled { lowest: 10, highest: 100, unit: text::MSG_TENTH_MINUTES, divisor: 10 },
        Preset::Whole(50),
    )
};
/// Slowest's speed in minutes.
pub static SLOWEST_SPEED: Setting = Setting {
    shown: Some(text::MSG_SHORT_SLOWEST_SPEED),
    ..Setting::new(
        spec::SLOWEST_SPEED,
        text::MSG_SLOWEST_SPEED,
        Control::Scaled { lowest: 10, highest: 60, unit: text::MSG_MINUTES, divisor: 1 },
        Preset::Whole(30),
    )
};

/// Each lane's speed and the seconds one of its units lasts: Slow's in seconds, Slower's in tenths of a minute and
/// Slowest's in minutes.
const LANES: [(&Setting, f64); 3] =
    [(&SLOW_SPEED, 1.0), (&SLOWER_SPEED, 6.0), (&SLOWEST_SPEED, 60.0)];

/// About how long a trip of one of the Snail's lanes takes, in seconds, by its place, as its speed sets it.
pub fn lane_seconds(spec: &llamatron_core::data::Data, lane: usize) -> f64 {
    let (setting, seconds_a_unit) = LANES[lane];
    let held = crate::values::number(spec, setting.key, setting.default_read().unwrap_or(0.0));
    held * seconds_a_unit
}

pub static SNAIL: Part = Part {
    name: spec::SNAIL,
    shown_name: text::MSG_SNAIL_NAME,
    settings: &[&SLOW, &SLOWER, &SLOW_SPEED, &SLOWER_SPEED, &SLOWEST_SPEED, &ON],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    // Each lane's three outputs to read, and the two weightings to move.
    offers: Offers {
        sources: &[
            constants::SLOW_X,
            constants::SLOW_Y,
            constants::SLOW_Z,
            constants::SLOWER_X,
            constants::SLOWER_Y,
            constants::SLOWER_Z,
            constants::SLOWEST_X,
            constants::SLOWEST_Y,
            constants::SLOWEST_Z,
        ],
        destinations: &[constants::SLOW, constants::SLOWER],
    },
    unhooks: &[],
};
