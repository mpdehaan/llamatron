// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive: a saturating curve, its amount set by how hard the sound is pushed into it.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::DriveEffect;
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::effects::{mix, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// How hard Drive starts pushing the sound, in percent.
const STARTING_AMOUNT: i64 = 33;

pub(crate) static CURVE: SettingDeclaration<ChoiceKind<DriveCurve>> = SettingDeclaration::new(
    spec::CURVE,
    text::MSG_EFFECT_CURVE_LABEL,
    ChoiceKind::named(text::MSG_CURVE_NAMES),
)
.defaulting_to(DriveCurve::Warm)
.short(text::MSG_EFFECT_CURVE_SHOWN);
pub(crate) static AMOUNT: SettingDeclaration<WholeKind> =
    declared::percent(spec::AMOUNT, text::MSG_EFFECT_AMOUNT_LABEL, STARTING_AMOUNT)
        .short(text::MSG_EFFECT_AMOUNT_SHOWN);
pub(crate) static MIX: SettingDeclaration<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: spec::DRIVE_EFFECT,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    knobs: &[],
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<DriveEffect>(),
    compiled,
    names: DriveEffect::names,
};

/// Drive as a block plays it: its Curve, pushed as hard as its Amount says.
fn compiled(data: &Data, _rate: f64) -> CompiledEffect {
    let effect = DriveEffect::from_data(data);
    let amount = effect.get(&AMOUNT) as f64 / FULL_PERCENT as f64;
    CompiledEffect::Drive(Box::new(Drive::new(effect.get(&CURVE), amount)))
}
