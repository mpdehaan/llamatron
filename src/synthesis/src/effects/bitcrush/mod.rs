// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bitcrush: fewer bits and a lower sample rate, with dither to soften the steps.

pub mod constants;
mod settings;
mod sound;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::Described;
use llamatron_core::editing::edited::{Edited, Editor};
use llamatron_core::editing::kinds::flag::Flag;
use llamatron_core::editing::kinds::step::Step;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{shown, synths};

pub use self::settings::BitcrushEffect;
pub use self::sound::*;
use crate::constants::spec;
use crate::effects::{mix, Entry, Kind};
use crate::{keys, Offers, FULL_PERCENT};

/// The fewest and the most bits Bitcrush keeps, and the bits it starts on.
const MIN_BITS: i64 = 1;
const MAX_BITS: i64 = 16;
const STARTING_BITS: i64 = 8;
/// The sample rates Bitcrush may hold a sound to, the first leaving it as it is.
pub const CRUSH_RATES: [i64; 11] =
    [0, 32000, 22050, 16000, 11025, 8000, 6000, 4000, 3000, 2000, 1000];
/// The sample rate that leaves the sound's own rate as it is.
const OWN_RATE: i64 = 0;

pub static BITS: SettingDeclaration<Whole> = keys::bounded(
    constants::BITS,
    text::MSG_EFFECT_BITS_LABEL,
    (MIN_BITS, MAX_BITS),
    synths::MSG_NUMBER_SHOWN,
)
.starting(STARTING_BITS)
.short(text::MSG_EFFECT_BITS_SHOWN);
pub static DITHER: SettingDeclaration<Flag> =
    SettingDeclaration::new(constants::DITHER, text::MSG_EFFECT_DITHER_LABEL, Flag)
        .short(text::MSG_EFFECT_DITHER_SHOWN);
/// The sample rate it holds a sound to, in hertz; 0 leaves the rate as it is.
pub static RATE: SettingDeclaration<Step> =
    keys::steps(spec::RATE, text::MSG_EFFECT_RATE_LABEL, &CRUSH_RATES, rate_shown)
        .short(text::MSG_EFFECT_RATE_SHOWN);
pub static MIX: SettingDeclaration<Whole> = mix(FULL_PERCENT);

/// A sample rate in hertz, the sound's own rate by the word for it.
fn rate_shown(hertz: i64) -> String {
    if hertz == OWN_RATE {
        synths::MSG_RATE_OFF_SHOWN.to_string()
    } else {
        shown::hertz(hertz)
    }
}

pub const ENTRY: Entry = Entry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: Offers::NOTHING,
    mix: Some(&MIX),
    editor: Editor::of::<BitcrushEffect>(),
    compiled,
    names: BitcrushEffect::names,
};

fn compiled(data: &Data, rate: f64) -> Kind {
    Kind::Bitcrush(Box::new(Bitcrush::compiled(&BitcrushEffect::from_data(data), rate)))
}
