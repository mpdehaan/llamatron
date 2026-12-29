// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap: four echoes, each its own time, synced to the beat or in milliseconds, level and switch, fed back from a
//! tap, and an analog mode with the darkness, noise, drive, wow and flutter of a bucket-brigade line. Its tab is drawn
//! by a layout of its own, a row a tap; its echoes start mixed in under the sound.

pub(crate) mod bucket_brigade;
pub mod constants;
mod pictures;
mod settings;
mod sound;
pub mod text;

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::listed_rational::ListedRationalKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::{fill, named};

pub(crate) use self::settings::{DelayMode, MultiTapEffect, TapSettings, TimeChange};
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, Unit};

/// How much of the echoes a new MultiTap mixes in.
const STARTING_MIX: i64 = 35;
/// The longest a tap's own time may be, in milliseconds; the most feedback, in percent; and the Tone's and the Low
/// cut's ranges, in hertz.
pub(crate) const MAX_TAP_MS: i64 = 4000;
pub(crate) const MAX_TAP_FEEDBACK: i64 = 90;
pub(crate) const MIN_TAP_TONE: i64 = 500;
pub(crate) const MAX_TAP_TONE: i64 = 18000;
pub(crate) const MIN_TAP_LOW_CUT: i64 = 20;
pub(crate) const MAX_TAP_LOW_CUT: i64 = 2000;
/// The taps' numbers, first to fourth, which Feedback from names a tap by; the tap fed back from unless another is
/// chosen, the last; and the shortest tap time in milliseconds.
const TAP_NUMBERS: [i64; TAP_COUNT] = [1, 2, 3, 4];
const LAST_TAP: i64 = TAP_NUMBERS[TAP_COUNT - 1];
const SHORTEST_TAP_MS: i64 = 1;
/// Every tap starts switched on.
const TAP_STARTS_ON: bool = true;
/// The widths a tap's time takes, as a division and in milliseconds, so that its line keeps its columns.
const DIVISION_WIDTH: usize = 5;
const TAP_MS_WIDTH: usize = 7;
/// The Analog starting point's levels and feedback in percent, its tone and low cut in hertz.
const ANALOG_TAP1_LEVEL: i64 = 80;
const ANALOG_TAP3_LEVEL: i64 = 55;
const ANALOG_TAP4_LEVEL: i64 = 35;
const ANALOG_FEEDBACK_PERCENT: i64 = 40;
const ANALOG_TONE_HERTZ: i64 = 3500;
const ANALOG_LOW_CUT_HERTZ: i64 = 120;
const ANALOG_FEEDBACK_FROM: i64 = 3;
/// The Analog starting point's tap divisions, first to fourth, each a numerator and a denominator of a whole note.
const ANALOG_DIVISIONS: [(i128, i128); 4] = [(3, 16), (1, 4), (3, 8), (1, 2)];

/// The divisions of the beat a synced tap may take, worked out once from their table.
fn divisions() -> &'static [Rational] {
    static DIVISIONS: OnceLock<Vec<Rational>> = OnceLock::new();
    DIVISIONS.get_or_init(|| {
        text::MSG_DELAY_DIVISION_NAMES.iter().map(|(division, _)| *division).collect()
    })
}

/// A division of the beat as a tap's picker shows it, by the name its table gives.
fn division_shown(division: Rational) -> String {
    let named = text::MSG_DELAY_DIVISION_NAMES.iter().find(|(each, _)| *each == division);
    named.map(|(_, name)| (*name).to_string()).unwrap_or_default()
}

/// A tap as Feedback from shows it, by its number.
fn tap_shown(tap: i64) -> String {
    named(text::MSG_TAP_SHOWN, &[(fill::NUMBER, tap.into())])
}

pub(crate) static MODE: Setting<ChoiceKind<DelayMode>> = Setting::new(
    spec::MODE,
    text::MSG_EFFECT_MODE_LABEL,
    ChoiceKind::named(text::MSG_DELAY_MODE_NAMES),
)
.defaulting_to(DelayMode::Digital)
.short(text::MSG_EFFECT_MODE_SHOWN);
pub(crate) static SYNC: Setting<FlagKind> =
    Setting::new(spec::SYNC, text::MSG_EFFECT_SYNC_LABEL, FlagKind)
        .defaulting_to(true)
        .short(text::MSG_EFFECT_SYNC_SHOWN);
pub(crate) static TIME_CHANGE: Setting<ChoiceKind<TimeChange>> = Setting::new(
    constants::TIME_CHANGE,
    text::MSG_EFFECT_TIME_CHANGE_LABEL,
    ChoiceKind::named(text::MSG_TIME_CHANGE_NAMES),
)
.short(text::MSG_EFFECT_TIME_CHANGE_SHOWN);

/// One tap's keys, by its file words and where it starts: its time as a division and in milliseconds, its level in
/// percent, on.
const fn tap(
    (division, ms, level, on): (&'static str, &'static str, &'static str, &'static str),
    starts: (Rational, i64, i64),
) -> TapSettings {
    let (division_start, ms_start, level_start) = starts;
    TapSettings {
        division: Setting::new(
            division,
            text::MSG_EFFECT_TAP_TIME_LABEL,
            ListedRationalKind::shown_by(divisions, division_shown),
        )
        .defaulting_to(division_start)
        .short(text::MSG_TAP_TIME_SHOWN),
        ms: declared::milliseconds(
            ms,
            text::MSG_EFFECT_TAP_TIME_LABEL,
            (SHORTEST_TAP_MS, MAX_TAP_MS),
        )
        .defaulting_to(ms_start)
        .short(text::MSG_TAP_TIME_SHOWN),
        level: declared::percent(level, text::MSG_EFFECT_TAP_LEVEL_LABEL, level_start)
            .short(text::MSG_TAP_LEVEL_SHOWN),
        on: Setting::new(on, text::MSG_EFFECT_TAP_ON_LABEL, FlagKind)
            .defaulting_to(TAP_STARTS_ON)
            .short(text::MSG_TAP_SHOWN_LABEL),
    }
}

pub(crate) static TAPS: [TapSettings; TAP_COUNT] = [
    tap(
        (constants::TAP1_DIVISION, constants::TAP1_MS, constants::TAP1_LEVEL, constants::TAP1_ON),
        (Rational::from_lowest_terms(1, 8), 250, 70),
    ),
    tap(
        (constants::TAP2_DIVISION, constants::TAP2_MS, constants::TAP2_LEVEL, constants::TAP2_ON),
        (Rational::from_lowest_terms(1, 4), 500, 50),
    ),
    tap(
        (constants::TAP3_DIVISION, constants::TAP3_MS, constants::TAP3_LEVEL, constants::TAP3_ON),
        (Rational::from_lowest_terms(3, 8), 750, 35),
    ),
    tap(
        (constants::TAP4_DIVISION, constants::TAP4_MS, constants::TAP4_LEVEL, constants::TAP4_ON),
        (Rational::from_lowest_terms(1, 2), 1000, 25),
    ),
];

pub(crate) static FEEDBACK_FROM: Setting<ListedNumberKind> = declared::steps(
    constants::FEEDBACK_FROM,
    text::MSG_EFFECT_FEEDBACK_FROM_LABEL,
    &TAP_NUMBERS,
    tap_shown,
)
.defaulting_to(LAST_TAP)
.short(text::MSG_EFFECT_FEEDBACK_FROM_SHOWN);
pub(crate) static FEEDBACK: Setting<WholeKind> = declared::gauge(
    spec::FEEDBACK,
    text::MSG_EFFECT_FEEDBACK_LABEL,
    (0, MAX_TAP_FEEDBACK),
    Unit::Percent,
)
.defaulting_to(25)
.short(text::MSG_EFFECT_FEEDBACK_SHOWN);
pub(crate) static TONE: Setting<WholeKind> = declared::gauge(
    constants::TONE,
    text::MSG_EFFECT_TONE_LABEL,
    (MIN_TAP_TONE, MAX_TAP_TONE),
    Unit::Hertz,
)
.defaulting_to(6000)
.short(text::MSG_EFFECT_TONE_SHOWN);
pub(crate) static LOW_CUT: Setting<WholeKind> = declared::gauge(
    constants::LOW_CUT,
    text::MSG_EFFECT_LOW_CUT_LABEL,
    (MIN_TAP_LOW_CUT, MAX_TAP_LOW_CUT),
    Unit::Hertz,
)
.defaulting_to(80)
.short(text::MSG_EFFECT_LOW_CUT_SHOWN);
pub(crate) static DARKNESS: Setting<WholeKind> =
    declared::percent(constants::DARKNESS, text::MSG_EFFECT_DARKNESS_LABEL, 35)
        .short(text::MSG_EFFECT_DARKNESS_SHOWN);
pub(crate) static NOISE: Setting<WholeKind> =
    declared::percent(spec::NOISE, text::MSG_EFFECT_NOISE_LABEL, 15)
        .short(text::MSG_EFFECT_NOISE_SHOWN);
pub(crate) static DRIVE: Setting<WholeKind> =
    declared::percent(spec::DRIVE, shared::MSG_DRIVE_LABEL, 30).short(shared::MSG_DRIVE_SHOWN);
pub(crate) static WOW: Setting<WholeKind> =
    declared::percent(constants::WOW, shared::MSG_WOW_LABEL, 10).short(shared::MSG_WOW_SHOWN);
pub(crate) static FLUTTER: Setting<WholeKind> =
    declared::percent(constants::FLUTTER, shared::MSG_FLUTTER_LABEL, 5)
        .short(shared::MSG_FLUTTER_SHOWN);
pub(crate) static MIX: Setting<WholeKind> = mix(STARTING_MIX);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<MultiTapEffect>(),
    compiled,
    pictures: pictures::PLAN,
    gain_decibels: -1.7,
    made_for: None,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::MultiTap(Box::new(MultiTap::compiled(&MultiTapEffect::from_data(data), rate)))
}
