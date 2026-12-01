// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snail: slow chaotic circuits, two weighted against each other, A and B, whose paths wander over seconds to an
//! hour, each lane's speed about how long one trip of it from side to side takes.

mod sound;

use llamatron_names::spec;
use llamatron_strings::synths;

pub use self::sound::*;
use super::{names, texts, ON};
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

/// How far either way a weighting reaches, in percent.
const WEIGHTING_REACH: i64 = 100;

pub static SLOW: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SLOW),
    read: Read::Fraction,
    ..Setting::new(
        spec::SLOW,
        texts::MSG_SLOW,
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
    shown: Some(texts::MSG_SHORT_SLOWER),
    read: Read::Fraction,
    ..Setting::new(
        spec::SLOWER,
        texts::MSG_SLOWER,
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
    shown: Some(texts::MSG_SHORT_SLOW_SPEED),
    ..Setting::new(
        spec::SLOW_SPEED,
        texts::MSG_SLOW_SPEED,
        Control::Scaled {
            lowest: 5,
            highest: 60,
            unit: texts::MSG_SECONDS,
            divisor: 1,
        },
        Preset::Whole(30),
    )
};
/// Slower's speed in tenths of a minute.
pub static SLOWER_SPEED: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SLOWER_SPEED),
    ..Setting::new(
        spec::SLOWER_SPEED,
        texts::MSG_SLOWER_SPEED,
        Control::Scaled {
            lowest: 10,
            highest: 100,
            unit: texts::MSG_TENTH_MINUTES,
            divisor: 10,
        },
        Preset::Whole(50),
    )
};
/// Slowest's speed in minutes.
pub static SLOWEST_SPEED: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SLOWEST_SPEED),
    ..Setting::new(
        spec::SLOWEST_SPEED,
        texts::MSG_SLOWEST_SPEED,
        Control::Scaled {
            lowest: 10,
            highest: 60,
            unit: texts::MSG_MINUTES,
            divisor: 1,
        },
        Preset::Whole(30),
    )
};

/// Each lane's speed and the seconds one of its units lasts: Slow's in seconds, Slower's in tenths of a minute and
/// Slowest's in minutes.
const LANES: [(&Setting, f64); 3] = [
    (&SLOW_SPEED, 1.0),
    (&SLOWER_SPEED, 6.0),
    (&SLOWEST_SPEED, 60.0),
];

/// About how long a trip of one of the Snail's lanes takes, in seconds, by its place, as its speed sets it.
pub fn lane_seconds(spec: &rmpv::Value, lane: usize) -> f64 {
    let (setting, seconds_a_unit) = LANES[lane];
    let held =
        crate::protocol::values::number(spec, setting.key, setting.default_read().unwrap_or(0.0));
    held * seconds_a_unit
}

pub static SNAIL: Part = Part {
    name: spec::SNAIL,
    shown_name: texts::MSG_SNAIL_NAME,
    settings: &[
        &SLOW,
        &SLOWER,
        &SLOW_SPEED,
        &SLOWER_SPEED,
        &SLOWEST_SPEED,
        &ON,
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    // Each lane's three outputs to read, and the two weightings to move.
    offers: Offers {
        sources: &[
            names::SLOW_X,
            names::SLOW_Y,
            names::SLOW_Z,
            names::SLOWER_X,
            names::SLOWER_Y,
            names::SLOWER_Z,
            names::SLOWEST_X,
            names::SLOWEST_Y,
            names::SLOWEST_Z,
        ],
        destinations: &[names::SLOW, names::SLOWER],
    },
    unhooks: &[],
};
