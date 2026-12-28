// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's own ADSR: its sixteen rates of each stage and its sixteen sustain levels.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::marks;

pub(crate) use self::settings::SidAdsrEnvelope;
pub(crate) use self::sound::*;
use super::{pictures, text as shared};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::{declared, Part};

/// The steps of the chip's rate table, the last of them, and how many times an attack's a decay or a release takes.
const RATE_STEPS: usize = 16;
const LAST_RATE_STEP: i64 = RATE_STEPS as i64 - 1;
const FALL_TIMES: i64 = 3;

/// The milliseconds the attack of each step of the chip's rate table takes, as the chip's documents give them, which
/// its page shows beside the step.
pub(crate) const ATTACK_MILLISECONDS: [i64; RATE_STEPS] =
    [2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000];
/// The milliseconds a decay or a release of each step takes: three times its attack, the chip's counter falling
/// through its exponential divisions.
pub(crate) const FALL_MILLISECONDS: [i64; RATE_STEPS] = times_over(ATTACK_MILLISECONDS, FALL_TIMES);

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

/// Where the chip's attack, decay and release start in its rate table, and its loudest sustain and where it starts.
const STARTING_FALL: i64 = 9;
const LOUDEST_SUSTAIN: i64 = 15;
const STARTING_SUSTAIN: i64 = 10;

pub(crate) static ATTACK: Setting<WholeKind> =
    declared::rate_step(spec::ATTACK, synth_text::MSG_ATTACK, LAST_RATE_STEP);
pub(crate) static DECAY: Setting<WholeKind> =
    declared::rate_step(spec::DECAY, synth_text::MSG_DECAY, LAST_RATE_STEP)
        .defaulting_to(STARTING_FALL);
pub(crate) static SUSTAIN: Setting<WholeKind> = declared::bounded(
    spec::SUSTAIN,
    shared::MSG_SUSTAIN,
    (0, LOUDEST_SUSTAIN),
    marks::MSG_LEVEL_SHOWN,
)
.defaulting_to(STARTING_SUSTAIN);
pub(crate) static RELEASE: Setting<WholeKind> =
    declared::rate_step(spec::RELEASE, shared::MSG_RELEASE, LAST_RATE_STEP)
        .defaulting_to(STARTING_FALL);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::note(MovedBy::Every)]);

pub(crate) static SID_ADSR: Part = Part {
    name: spec::SID_ADSR,
    shown_name: text::MSG_SID_ADSR_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};
