// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive: a saturating curve, its amount set by how hard the sound is pushed into it.

mod pictures;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::settings::DriveEffect;
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::effects::{mix, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// How hard Drive starts pushing the sound, in percent.
const STARTING_AMOUNT: i64 = 33;

pub(crate) static CURVE: Setting<ChoiceKind<DriveCurve>> = Setting::new(
    spec::CURVE,
    text::MSG_EFFECT_CURVE_LABEL,
    ChoiceKind::named(text::MSG_CURVE_NAMES),
)
.defaulting_to(DriveCurve::Warm)
.short(text::MSG_EFFECT_CURVE_SHOWN);
pub(crate) static AMOUNT: Setting<WholeKind> =
    declared::percent(spec::AMOUNT, text::MSG_EFFECT_AMOUNT_LABEL, STARTING_AMOUNT)
        .short(text::MSG_EFFECT_AMOUNT_SHOWN);
pub(crate) static MIX: Setting<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: spec::DRIVE_EFFECT,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<DriveEffect>(),
    compiled,
    pictures: pictures::PLAN,
    gain_decibels: 3.8,
    made_for: None,
};

/// Drive as a block plays it: its Curve, pushed as hard as its Amount says.
fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Drive(Box::new(compiled_drive(data, rate)))
}

fn compiled_drive(data: &Data, rate: f64) -> Drive {
    let effect = DriveEffect::from_data(data);
    let amount = effect.get(&AMOUNT) as f64 / FULL_PERCENT as f64;
    Drive::new(effect.get(&CURVE), amount, rate)
}
