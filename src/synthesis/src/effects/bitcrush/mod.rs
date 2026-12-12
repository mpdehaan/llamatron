// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush: fewer bits and a lower sample rate, with dither to soften the steps.

pub(crate) mod constants;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{shown, synths};

pub(crate) use self::settings::BitcrushEffect;
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::effects::{mix, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// The fewest and the most bits Bitcrush keeps, and the bits it starts on.
const MIN_BITS: i64 = 1;
const MAX_BITS: i64 = 16;
const STARTING_BITS: i64 = 8;
/// The sample rates Bitcrush may hold a sound to, the first leaving it as it is.
pub(crate) const CRUSH_RATES: [i64; 11] =
    [0, 32000, 22050, 16000, 11025, 8000, 6000, 4000, 3000, 2000, 1000];
/// The sample rate that leaves the sound's own rate as it is.
const OWN_RATE: i64 = 0;

pub(crate) static BITS: SettingDeclaration<WholeKind> = declared::bounded(
    constants::BITS,
    text::MSG_EFFECT_BITS_LABEL,
    (MIN_BITS, MAX_BITS),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(STARTING_BITS)
.short(text::MSG_EFFECT_BITS_SHOWN);
pub(crate) static DITHER: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(constants::DITHER, text::MSG_EFFECT_DITHER_LABEL, FlagKind)
        .short(text::MSG_EFFECT_DITHER_SHOWN);
/// The sample rate it holds a sound to, in hertz; 0 leaves the rate as it is.
pub(crate) static RATE: SettingDeclaration<ListedNumber> =
    declared::steps(spec::RATE, text::MSG_EFFECT_RATE_LABEL, &CRUSH_RATES, rate_shown)
        .short(text::MSG_EFFECT_RATE_SHOWN);
pub(crate) static MIX: SettingDeclaration<WholeKind> = mix(FULL_PERCENT);

/// A sample rate in hertz, the sound's own rate by the word for it.
fn rate_shown(hertz: i64) -> String {
    if hertz == OWN_RATE {
        synths::MSG_RATE_OFF_SHOWN.to_string()
    } else {
        shown::hertz(hertz)
    }
}

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    knobs: &[],
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<BitcrushEffect>(),
    compiled,
    names: BitcrushEffect::names,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Bitcrush(Box::new(Bitcrush::compiled(&BitcrushEffect::from_data(data), rate)))
}
