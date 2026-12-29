// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texture Space: an enormous space whose tail lasts from half a second to two minutes, or swells up before it falls,
//! climbs in octaves by its shimmer, and holds its sound for good while it goes on moving.

pub mod constants;
mod settings;
mod sound;
#[cfg(test)]
mod tests;
pub(crate) mod text;

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;
use llamatron_strings::synths::MSG_SECONDS_SHOWN;
use llamatron_strings::template::{named, TemplateValue};
use llamatron_strings::text::fill;

pub(crate) use self::settings::{ShimmerInterval, TextureSpaceEffect};
pub(crate) use self::sound::*;
use crate::effects::knobs::Knob;
use crate::effects::pictures::tail;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::pictures::{MovedBy, PicturePlan};
use crate::{declared, MatrixOffers, Unit};

/// How much of the space a new Texture Space mixes in.
const START_MIX: i64 = 30;
/// The Decay's values in milliseconds: below zero a swell's time, zero the middle, above zero a decay's time. A synced
/// Decay's values below zero are a swell's sixteenths of a whole note, its values above zero the same decays.
const MILLISECONDS_A_SECOND: i64 = 1000;
const SWELL_MILLISECONDS: [i64; 10] =
    [-4000, -3000, -2000, -1500, -1000, -700, -500, -300, -200, -100];
const DECAY_MILLISECONDS: [i64; 16] = [
    500, 700, 1000, 1500, 2000, 3000, 5000, 7000, 10000, 15000, 20000, 30000, 45000, 60000, 90000,
    120000,
];
const MIDDLE: i64 = 0;
const DECAY_VALUES: [i64; 27] = joined(&SWELL_MILLISECONDS, &DECAY_MILLISECONDS);
const SYNCED_DECAY_VALUES: [i64; 25] = joined(&SWELL_SIXTEENTHS, &DECAY_MILLISECONDS);
const SWELL_DIVISIONS: usize = text::MSG_SWELL_DIVISION_NAMES.len();
const SWELL_SIXTEENTHS: [i64; SWELL_DIVISIONS] = swell_sixteenths();
const START_DECAY: i64 = 10000;
/// Size's range and start, in percent; Pre-delay's most, in milliseconds; Damping's start, in percent; the Low and
/// High levels' most, in decibels either way; Motion's most and start, in tenths of a millisecond.
const SIZE_RANGE: (i64, i64) = (5, 100);
const START_SIZE: i64 = 70;
const MOST_PRE_DELAY: i64 = 2000;
const START_DAMPING: i64 = 20;
const MOST_LEVEL_DECIBELS: i64 = 12;
const MOTION_RANGE: (i64, i64) = (0, 80);
const START_MOTION: i64 = 10;
/// Pace's values in hundredths of a hertz, and its start.
const HUNDREDTHS: f64 = 100.0;
const PACE_HUNDREDTHS: [i64; 12] = [5, 10, 15, 20, 30, 50, 70, 100, 150, 200, 300, 500];
const START_PACE: i64 = 30;

/// The swell's values, each sixteenths of a whole note as a value below zero, longest first.
const fn swell_sixteenths() -> [i64; SWELL_DIVISIONS] {
    let mut values = [0; SWELL_DIVISIONS];
    let mut place = 0;
    while place < values.len() {
        values[place] = -text::MSG_SWELL_DIVISION_NAMES[place].0;
        place += 1;
    }
    values
}

/// A Decay's values: the swell's, the middle and the decay's, in order.
const fn joined<const SWELLS: usize, const DECAYS: usize, const ALL: usize>(
    swells: &[i64; SWELLS],
    decays: &[i64; DECAYS],
) -> [i64; ALL] {
    let mut values = [MIDDLE; ALL];
    let mut place = 0;
    while place < SWELLS {
        values[place] = swells[place];
        place += 1;
    }
    while place < SWELLS + DECAYS {
        values[place + 1] = decays[place - SWELLS];
        place += 1;
    }
    values
}

/// A number of seconds as a picker shows it: whole where it is whole, else in its fewest decimals.
fn seconds_of(milliseconds: i64) -> TemplateValue {
    if milliseconds % MILLISECONDS_A_SECOND == 0 {
        TemplateValue::Whole(milliseconds / MILLISECONDS_A_SECOND)
    } else {
        TemplateValue::Float(milliseconds as f64 / MILLISECONDS_A_SECOND as f64)
    }
}

/// A free Decay as its picker shows it: "swell 2 s", "middle" or "10 s".
fn decay_shown(value: i64) -> String {
    match value {
        MIDDLE => text::MSG_DECAY_MIDDLE_SHOWN.to_string(),
        swell if swell < MIDDLE => {
            named(text::MSG_SWELL_SECONDS_SHOWN, &[(fill::NUMBER, seconds_of(-swell))])
        }
        decay => named(MSG_SECONDS_SHOWN, &[(fill::NUMBER, seconds_of(decay))]),
    }
}

/// A synced Decay as its picker shows it: "swell 1/4", "middle" or "10 s".
fn synced_decay_shown(value: i64) -> String {
    let division =
        text::MSG_SWELL_DIVISION_NAMES.iter().find(|(sixteenths, _)| -value == *sixteenths);
    match division {
        Some((_, name)) => named(text::MSG_SWELL_DIVISION_SHOWN, &[(fill::NAME, (*name).into())]),
        None => decay_shown(value),
    }
}

/// A Pace as its picker shows it: "0.3 Hz".
fn pace_shown(hundredths: i64) -> String {
    named(text::MSG_PACE_HERTZ_SHOWN, &[(fill::NUMBER, (hundredths as f64 / HUNDREDTHS).into())])
}

pub(crate) static DECAY: Setting<ListedNumberKind> =
    declared::steps(constants::DECAY, text::MSG_DECAY_LABEL, &DECAY_VALUES, decay_shown)
        .defaulting_to(START_DECAY)
        .short(text::MSG_DECAY_SHOWN);
pub(crate) static SYNCED_DECAY: Setting<ListedNumberKind> = declared::steps(
    constants::SYNCED_DECAY,
    text::MSG_DECAY_LABEL,
    &SYNCED_DECAY_VALUES,
    synced_decay_shown,
)
.defaulting_to(START_DECAY)
.short(text::MSG_DECAY_SHOWN);
pub(crate) static SYNC: Setting<FlagKind> =
    Setting::new(constants::SYNC, text::MSG_SYNC_LABEL, FlagKind).short(text::MSG_SYNC_SHOWN);
pub(crate) static SIZE: Setting<WholeKind> =
    declared::gauge(constants::SIZE, text::MSG_SIZE_LABEL, SIZE_RANGE, Unit::Percent)
        .defaulting_to(START_SIZE)
        .short(text::MSG_SIZE_SHOWN);
pub(crate) static PRE_DELAY: Setting<WholeKind> =
    declared::milliseconds(constants::PRE_DELAY, shared::MSG_PRE_DELAY_LABEL, (0, MOST_PRE_DELAY))
        .short(shared::MSG_PRE_DELAY_SHOWN);
pub(crate) static DAMPING: Setting<WholeKind> =
    declared::percent(constants::DAMPING, text::MSG_DAMPING_LABEL, START_DAMPING)
        .short(text::MSG_DAMPING_SHOWN);
pub(crate) static LOW: Setting<WholeKind> =
    declared::shelf(constants::LOW, text::MSG_LOW_LABEL, MOST_LEVEL_DECIBELS, 1)
        .short(text::MSG_LOW_SHOWN);
pub(crate) static HIGH: Setting<WholeKind> =
    declared::shelf(constants::HIGH, text::MSG_HIGH_LABEL, MOST_LEVEL_DECIBELS, 1)
        .short(text::MSG_HIGH_SHOWN);
pub(crate) static MOTION: Setting<WholeKind> = declared::gauge(
    constants::MOTION,
    text::MSG_MOTION_LABEL,
    MOTION_RANGE,
    Unit::TenthMilliseconds,
)
.defaulting_to(START_MOTION)
.short(text::MSG_MOTION_SHOWN);
pub(crate) static PACE: Setting<ListedNumberKind> =
    declared::steps(constants::PACE, text::MSG_PACE_LABEL, &PACE_HUNDREDTHS, pace_shown)
        .defaulting_to(START_PACE)
        .short(text::MSG_PACE_SHOWN);
pub(crate) static SHIMMER: Setting<WholeKind> =
    declared::percent(constants::SHIMMER, text::MSG_SHIMMER_LABEL, 0)
        .short(text::MSG_SHIMMER_SHOWN);
pub(crate) static INTERVAL: Setting<ChoiceKind<ShimmerInterval>> =
    Setting::new(constants::INTERVAL, text::MSG_INTERVAL_LABEL, ChoiceKind::built(interval_names))
        .defaulting_to(ShimmerInterval::OctaveUp)
        .short(text::MSG_INTERVAL_SHOWN);

/// The shimmer's intervals, each shown by its octaves up or down, the fifth by its name, worked out once.
fn interval_names() -> &'static [(&'static str, &'static str)] {
    const TWO_OCTAVES: i64 = 2;
    static NAMES: OnceLock<[(&'static str, &'static str); 4]> = OnceLock::new();
    NAMES.get_or_init(|| {
        let shown =
            |octaves: i64| -> &'static str { Box::leak(shown::octaves(octaves).into_boxed_str()) };
        [
            (constants::OCTAVE_UP, shown(1)),
            (constants::TWO_OCTAVES_UP, shown(TWO_OCTAVES)),
            (constants::FIFTH_UP, text::MSG_FIFTH_UP_SHOWN),
            (constants::OCTAVE_DOWN, shown(-1)),
        ]
    })
}
pub(crate) static HOLD: Setting<FlagKind> =
    Setting::new(constants::HOLD, text::MSG_HOLD_LABEL, FlagKind).short(text::MSG_HOLD_SHOWN);
pub(crate) static KILL: Setting<FlagKind> =
    Setting::new(constants::KILL, text::MSG_KILL_LABEL, FlagKind).short(text::MSG_KILL_SHOWN);
pub(crate) static MIX: Setting<WholeKind> = mix(START_MIX);

/// How it is drawn.
pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[tail(
    MovedBy::EveryBut(
        const {
            &[
                LOW.id(),
                HIGH.id(),
                MOTION.id(),
                PACE.id(),
                SHIMMER.id(),
                INTERVAL.id(),
                HOLD.id(),
                KILL.id(),
                MIX.id(),
            ]
        },
    ),
    |inputs| tail_of(&TextureSpaceEffect::from_data(inputs.part), inputs),
)]);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers { sources: &[], destinations: &[Knob::Hold.offer(), Knob::Kill.offer()] },
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<TextureSpaceEffect>(),
    compiled,
    pictures: PICTURES,
    gain_decibels: 3.0,
    made_for: None,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    let effect = TextureSpaceEffect::from_data(data);
    CompiledEffect::TextureSpace(Box::new(TextureSpace::compiled(&effect, rate)))
}
