// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chorus: copies of the sound read from one short delay memory at moving delays, as the bucket-brigade circuits of
//! the chorus and ensemble units make them, each circuit a choice of how many copies, how they move and where they go.

pub mod constants;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::settings::{ChorusCircuit, ChorusEffect};
pub(crate) use self::sound::*;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// Where Speed and Depth start: the circuit's own speed and depth, in the middle of their range.
const CIRCUITS_OWN: i64 = FULL_PERCENT / 2;

pub(crate) static CIRCUIT: Setting<ChoiceKind<ChorusCircuit>> = Setting::new(
    constants::CIRCUIT,
    text::MSG_CIRCUIT_LABEL,
    ChoiceKind::named(text::MSG_CIRCUIT_NAMES),
)
.short(text::MSG_CIRCUIT_SHOWN);
pub(crate) static SPEED: Setting<WholeKind> =
    declared::percent(constants::SPEED, shared::MSG_SPEED_LABEL, CIRCUITS_OWN)
        .short(shared::MSG_SPEED_SHOWN);
pub(crate) static DEPTH: Setting<WholeKind> =
    declared::percent(constants::DEPTH, text::MSG_DEPTH_LABEL, CIRCUITS_OWN)
        .short(text::MSG_DEPTH_SHOWN);
/// The string ensembles have no dry sound: every copy moves, and none is the steady voice the others are heard against.
pub(crate) static MIX: Setting<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<ChorusEffect>(),
    compiled,
    gain_decibels: 0.5,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Chorus(Box::new(Chorus::compiled(&ChorusEffect::from_data(data), rate)))
}
