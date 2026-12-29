// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape: a reel-to-reel's saturation, its head bump and its top, at three speeds.

mod bump;
pub(crate) mod constants;
mod magnetic;
mod pictures;
mod settings;
mod side;
mod sound;
pub(crate) mod text;
mod wear;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::{fill, named};

pub(crate) use self::settings::TapeEffect;
pub(crate) use self::side::TapeSample;
pub(crate) use self::sound::*;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// How hard the tape is pushed, and how much its head bump lifts, as it starts, in percent.
const HALF: i64 = FULL_PERCENT / 2;
/// How rough the tape's surface starts, in percent.
const STARTING_ASPERITY: i64 = 25;

pub(crate) static DRIVE: Setting<WholeKind> =
    declared::percent(constants::DRIVE, shared::MSG_DRIVE_LABEL, HALF)
        .short(shared::MSG_DRIVE_SHOWN);
/// The speeds the tape may run at, in inches a second, slowest first, and the one it starts at.
pub(crate) const SPEEDS: [Rational; 3] =
    [Rational::from_lowest_terms(15, 2), Rational::whole(15), Rational::whole(30)];
const STARTING_SPEED: Rational = Rational::whole(15);
pub(crate) static SPEED: Setting<ListedNumberKind<Rational>> = Setting::new(
    constants::SPEED,
    shared::MSG_SPEED_LABEL,
    ListedNumberKind::shown_by(&SPEEDS, speed_shown),
)
.defaulting_to(STARTING_SPEED)
.short(shared::MSG_SPEED_SHOWN);
/// A speed as its picker shows it, in inches a second: "7.5 IPS".
fn speed_shown(speed: Rational) -> String {
    named(text::MSG_SPEED_SHOWN, &[(fill::NUMBER, speed.into())])
}

pub(crate) static BUMP: Setting<WholeKind> =
    declared::percent(constants::BUMP, text::MSG_BUMP_LABEL, HALF).short(text::MSG_BUMP_SHOWN);
/// Whether a mono sound reaching the tape becomes stereo, its two tracks each with parts and noises of its own.
pub(crate) static STEREO: Setting<FlagKind> =
    Setting::new(constants::STEREO, shared::MSG_STEREO_LABEL, FlagKind)
        .short(shared::MSG_STEREO_SHOWN);
pub(crate) static WOW: Setting<WholeKind> =
    declared::percent(constants::WOW, shared::MSG_WOW_LABEL, 0).short(shared::MSG_WOW_SHOWN);
pub(crate) static FLUTTER: Setting<WholeKind> =
    declared::percent(constants::FLUTTER, shared::MSG_FLUTTER_LABEL, 0)
        .short(shared::MSG_FLUTTER_SHOWN);
pub(crate) static ASPERITY: Setting<WholeKind> =
    declared::percent(constants::ASPERITY, text::MSG_ASPERITY_LABEL, STARTING_ASPERITY)
        .short(text::MSG_ASPERITY_SHOWN);
pub(crate) static HISS: Setting<WholeKind> =
    declared::percent(constants::HISS, text::MSG_HISS_LABEL, 0).short(text::MSG_HISS_SHOWN);
pub(crate) static WEAR: Setting<WholeKind> =
    declared::percent(constants::WEAR, text::MSG_WEAR_LABEL, 0).short(text::MSG_WEAR_SHOWN);
pub(crate) static DROPOUTS: Setting<WholeKind> =
    declared::percent(constants::DROPOUTS, text::MSG_DROPOUTS_LABEL, 0)
        .short(text::MSG_DROPOUTS_SHOWN);
pub(crate) static MIX: Setting<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<TapeEffect>(),
    compiled,
    pictures: pictures::PLAN,
    gain_decibels: 0.0,
    made_for: None,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Tape(Box::new(Tape::compiled(&TapeEffect::from_data(data), rate)))
}
