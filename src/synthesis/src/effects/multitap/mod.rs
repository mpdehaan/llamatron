// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap: four echoes, each its own time, synced to the beat or in milliseconds, level and switch, fed back from a
//! tap, and an analog mode with the darkness, noise, drive, wow and flutter of a bucket-brigade line. Its tab is drawn
//! by a layout of its own, a row a tap; its echoes start mixed in under the sound.

pub(crate) mod bucket_brigade;
pub mod constants;
mod settings;
mod sound;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::{DelayMode, MultiTapEffect, TapSettings, TimeChange};
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::effects::{mix, CompiledEffect, EffectEntry};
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
/// A third, for the triplet divisions; and each division of the beat a synced tap may take, with the quarter notes it
/// lasts.
const THIRD: f64 = 1.0 / 3.0;
pub(crate) const DELAY_DIVISIONS: [(&str, f64); 13] = [
    ("1/32", 0.125),
    ("1/16t", 0.25 * 2.0 * THIRD),
    ("1/16", 0.25),
    ("1/16d", 0.375),
    ("1/8t", THIRD),
    ("1/8", 0.5),
    ("1/8d", 0.75),
    ("1/4t", 2.0 * THIRD),
    ("1/4", 1.0),
    ("1/4d", 1.5),
    ("1/2", 2.0),
    ("1/2d", 3.0),
    ("1/1", 4.0),
];
/// The tap fed back from unless another is chosen, the last; and the shortest tap time in milliseconds.
const LAST_TAP: &str = "4";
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
const ANALOG_FEEDBACK_FROM: &str = "3";

pub(crate) static MODE: SettingDeclaration<ChoiceKind<DelayMode>> = SettingDeclaration::new(
    spec::MODE,
    text::MSG_EFFECT_MODE_LABEL,
    ChoiceKind::named(text::MSG_DELAY_MODE_NAMES),
)
.defaulting_to(DelayMode::Digital)
.short(text::MSG_EFFECT_MODE_SHOWN);
pub(crate) static SYNC: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::SYNC, text::MSG_EFFECT_SYNC_LABEL, FlagKind)
        .defaulting_to(true)
        .short(text::MSG_EFFECT_SYNC_SHOWN);
pub(crate) static TIME_CHANGE: SettingDeclaration<ChoiceKind<TimeChange>> =
    SettingDeclaration::new(
        constants::TIME_CHANGE,
        text::MSG_EFFECT_TIME_CHANGE_LABEL,
        ChoiceKind::named(text::MSG_TIME_CHANGE_NAMES),
    )
    .short(text::MSG_EFFECT_TIME_CHANGE_SHOWN);

/// One tap's keys, by its file words and where it starts: its time as a division and in milliseconds, its level in
/// percent, on.
const fn tap(
    (division, ms, level, on): (&'static str, &'static str, &'static str, &'static str),
    starts: (&'static str, i64, i64),
) -> TapSettings {
    let (division_start, ms_start, level_start) = starts;
    TapSettings {
        division: SettingDeclaration::new(
            division,
            text::MSG_EFFECT_TAP_TIME_LABEL,
            WordListKind::named(text::MSG_DELAY_DIVISION_NAMES),
        )
        .defaulting_to(division_start),
        ms: declared::milliseconds(
            ms,
            text::MSG_EFFECT_TAP_TIME_LABEL,
            (SHORTEST_TAP_MS, MAX_TAP_MS),
        )
        .defaulting_to(ms_start),
        level: declared::percent(level, text::MSG_EFFECT_TAP_LEVEL_LABEL, level_start),
        on: SettingDeclaration::new(on, text::MSG_EFFECT_TAP_ON_LABEL, FlagKind)
            .defaulting_to(TAP_STARTS_ON),
    }
}

pub(crate) static TAPS: [TapSettings; TAP_COUNT] = [
    tap(
        (constants::TAP1_DIVISION, constants::TAP1_MS, constants::TAP1_LEVEL, constants::TAP1_ON),
        ("1/8", 250, 70),
    ),
    tap(
        (constants::TAP2_DIVISION, constants::TAP2_MS, constants::TAP2_LEVEL, constants::TAP2_ON),
        ("1/4", 500, 50),
    ),
    tap(
        (constants::TAP3_DIVISION, constants::TAP3_MS, constants::TAP3_LEVEL, constants::TAP3_ON),
        ("1/4d", 750, 35),
    ),
    tap(
        (constants::TAP4_DIVISION, constants::TAP4_MS, constants::TAP4_LEVEL, constants::TAP4_ON),
        ("1/2", 1000, 25),
    ),
];

pub(crate) static FEEDBACK_FROM: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    constants::FEEDBACK_FROM,
    text::MSG_EFFECT_FEEDBACK_FROM_LABEL,
    WordListKind::named(text::MSG_FEEDBACK_FROM_NAMES),
)
.defaulting_to(LAST_TAP)
.short(text::MSG_EFFECT_FEEDBACK_FROM_SHOWN);
pub(crate) static FEEDBACK: SettingDeclaration<WholeKind> = declared::gauge(
    spec::FEEDBACK,
    text::MSG_EFFECT_FEEDBACK_LABEL,
    (0, MAX_TAP_FEEDBACK),
    Unit::Percent,
)
.defaulting_to(25)
.short(text::MSG_EFFECT_FEEDBACK_SHOWN);
pub(crate) static TONE: SettingDeclaration<WholeKind> = declared::gauge(
    constants::TONE,
    text::MSG_EFFECT_TONE_LABEL,
    (MIN_TAP_TONE, MAX_TAP_TONE),
    Unit::Hertz,
)
.defaulting_to(6000)
.short(text::MSG_EFFECT_TONE_SHOWN);
pub(crate) static LOW_CUT: SettingDeclaration<WholeKind> = declared::gauge(
    constants::LOW_CUT,
    text::MSG_EFFECT_LOW_CUT_LABEL,
    (MIN_TAP_LOW_CUT, MAX_TAP_LOW_CUT),
    Unit::Hertz,
)
.defaulting_to(80)
.short(text::MSG_EFFECT_LOW_CUT_SHOWN);
pub(crate) static DARKNESS: SettingDeclaration<WholeKind> =
    declared::percent(constants::DARKNESS, text::MSG_EFFECT_DARKNESS_LABEL, 35)
        .short(text::MSG_EFFECT_DARKNESS_SHOWN);
pub(crate) static NOISE: SettingDeclaration<WholeKind> =
    declared::percent(spec::NOISE, text::MSG_EFFECT_NOISE_LABEL, 15)
        .short(text::MSG_EFFECT_NOISE_SHOWN);
pub(crate) static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(spec::DRIVE, text::MSG_EFFECT_DRIVE_LABEL, 30)
        .short(text::MSG_EFFECT_DRIVE_SHOWN);
pub(crate) static WOW: SettingDeclaration<WholeKind> =
    declared::percent(constants::WOW, text::MSG_EFFECT_WOW_LABEL, 10)
        .short(text::MSG_EFFECT_WOW_SHOWN);
pub(crate) static FLUTTER: SettingDeclaration<WholeKind> =
    declared::percent(constants::FLUTTER, text::MSG_EFFECT_FLUTTER_LABEL, 5)
        .short(text::MSG_EFFECT_FLUTTER_SHOWN);
pub(crate) static MIX: SettingDeclaration<WholeKind> = mix(STARTING_MIX);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    knobs: &[],
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<MultiTapEffect>(),
    compiled,
    names: MultiTapEffect::names,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::MultiTap(Box::new(MultiTap::compiled(&MultiTapEffect::from_data(data), rate)))
}
