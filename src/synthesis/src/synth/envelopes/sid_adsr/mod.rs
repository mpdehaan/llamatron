// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's own ADSR: its sixteen rates of each stage and its sixteen sustain levels.

mod settings;
mod sound;

use llamatron_strings::marks;

pub use self::settings::SidAdsrEnvelope;
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Setting};

/// The steps of the chip's rate table, and how many times an attack's a decay or a release takes.
const RATE_STEPS: usize = 16;
const FALL_TIMES: i64 = 3;

/// The milliseconds the attack of each step of the chip's rate table takes, as the chip's documents give them, which
/// its page shows beside the step.
pub const ATTACK_MILLISECONDS: [i64; RATE_STEPS] =
    [2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000];
/// The milliseconds a decay or a release of each step takes: three times its attack, the chip's counter falling
/// through its exponential divisions.
pub const FALL_MILLISECONDS: [i64; RATE_STEPS] = times_over(ATTACK_MILLISECONDS, FALL_TIMES);

/// Each number of a list of the rate table's steps, so many times over.
const fn times_over(milliseconds: [i64; RATE_STEPS], times: i64) -> [i64; RATE_STEPS] {
    let mut each = milliseconds;
    let mut step = 0;
    while step < RATE_STEPS {
        each[step] *= times;
        step += 1;
    }
    each
}

pub static ATTACK: Setting = Setting::new(
    spec::ATTACK,
    text::MSG_ATTACK,
    Control::SidTime { highest: 15, milliseconds: &ATTACK_MILLISECONDS },
    Preset::Whole(0),
);
pub static DECAY: Setting = Setting::new(
    spec::DECAY,
    text::MSG_DECAY,
    Control::SidTime { highest: 15, milliseconds: &FALL_MILLISECONDS },
    Preset::Whole(9),
);
pub static SUSTAIN: Setting = Setting::new(
    spec::SUSTAIN,
    text::MSG_SUSTAIN,
    Control::bounded(0, 15, marks::MSG_LEVEL_SHOWN),
    Preset::Whole(10),
);
pub static RELEASE: Setting = Setting::new(
    spec::RELEASE,
    text::MSG_RELEASE,
    Control::SidTime { highest: 15, milliseconds: &FALL_MILLISECONDS },
    Preset::Whole(9),
);

pub static SID_ADSR: Part = Part {
    name: spec::SID_ADSR,
    shown_name: text::MSG_SID_ADSR_NAME,
    settings: &[&ATTACK, &DECAY, &SUSTAIN, &RELEASE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
