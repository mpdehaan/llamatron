// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tilt EQ: one knob that tips the whole spectrum around a pivot, lifting the treble and lowering the bass by as
//! much, or the other way round, with no character of its own.

pub mod constants;
mod settings;
mod sound;
#[cfg(test)]
mod tests;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::TiltEqEffect;
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::effects::frequency_steps::FrequencySteps;
use crate::effects::{CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers};

/// How far Tilt tips either end, in decibels, and how many of its steps make a decibel.
const MOST_DECIBELS: i64 = 6;
const STEPS_A_DECIBEL: i64 = 2;

/// The Pivot's steps, 1 kHz by default.
const PIVOT_STEPS: FrequencySteps =
    FrequencySteps { hertz: &[250, 500, 1_000, 2_000], start: 1_000 };

pub(crate) static TILT: SettingDeclaration<WholeKind> =
    declared::shelf(constants::TILT, text::MSG_TILT_LABEL, MOST_DECIBELS, STEPS_A_DECIBEL)
        .short(text::MSG_TILT_SHOWN);
pub(crate) static PIVOT: SettingDeclaration<ListedNumber> =
    PIVOT_STEPS.key(constants::PIVOT, text::MSG_PIVOT_LABEL).short(text::MSG_PIVOT_SHOWN);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers { sources: &[], destinations: &[spec::BLOCK_TILT, spec::BLOCK_PIVOT] },
    knobs: &[],
    mix: None,
    editor: SavedObjectAccess::of::<TiltEqEffect>(),
    compiled,
    names: TiltEqEffect::names,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::TiltEq(Box::new(TiltEq::compiled(&TiltEqEffect::from_data(data), rate)))
}
