// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 2: rooms and plates, dense and smooth from their first moment.

pub mod constants;
mod programs;
mod settings;
mod sound;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::Described;
use llamatron_core::editing::edited::{Edited, Editor};
use llamatron_core::editing::kinds::choice::Choice;
use llamatron_core::editing::kinds::one_of::OneOf;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{marks, synths};

pub use self::settings::{Reverb2Effect, Reverb2Program};
pub use self::sound::*;
use crate::effects::{mix, Entry, Kind};
use crate::{keys, Offers, Unit};

const START_MIX: i64 = 30;
/// The shortest decay of every program, in tenths of a second.
const SHORTEST_DECAY: i64 = 2;

/// A program's decay in tenths of a second, from the shortest to its longest.
const fn tenth_seconds(name: &'static str, longest: i64, start: i64) -> SettingDeclaration<Whole> {
    keys::gauge(name, text::MSG_DECAY_LABEL, (SHORTEST_DECAY, longest), Unit::TenthSeconds)
        .starting(start)
        .short(text::MSG_DECAY_SHOWN)
}

pub static PROGRAM: SettingDeclaration<Choice<Reverb2Program>> = SettingDeclaration::new(
    constants::PROGRAM,
    text::MSG_PROGRAM_LABEL,
    Choice::named(text::MSG_PROGRAM_NAMES),
)
.short(text::MSG_PROGRAM_SHOWN);
pub static HALL_DECAY: SettingDeclaration<Whole> = tenth_seconds(constants::HALL_DECAY, 300, 30);
pub static DECAY: SettingDeclaration<Whole> = tenth_seconds(constants::DECAY, 100, 30);
pub static DENSE_DECAY: SettingDeclaration<Whole> = tenth_seconds(constants::DENSE_DECAY, 1000, 25);
pub static HALL_PRE_DELAY: SettingDeclaration<Whole> =
    keys::milliseconds(constants::HALL_PRE_DELAY, text::MSG_PRE_DELAY_LABEL, (1, 250))
        .starting(25)
        .short(text::MSG_PRE_DELAY_SHOWN);
pub static PRE_DELAY: SettingDeclaration<Whole> =
    keys::milliseconds(constants::PRE_DELAY, text::MSG_PRE_DELAY_LABEL, (0, 999))
        .short(text::MSG_PRE_DELAY_SHOWN);
pub static HALL_POSITION: SettingDeclaration<Whole> = keys::bounded(
    constants::HALL_POSITION,
    text::MSG_POSITION_LABEL,
    (1, 14),
    synths::MSG_NUMBER_SHOWN,
)
.starting(10)
.short(text::MSG_POSITION_SHOWN);
pub static POSITION: SettingDeclaration<Whole> =
    keys::bounded(constants::POSITION, text::MSG_POSITION_LABEL, (1, 7), synths::MSG_NUMBER_SHOWN)
        .starting(5)
        .short(text::MSG_POSITION_SHOWN);
pub static DIFFUSION: SettingDeclaration<OneOf> = SettingDeclaration::new(
    constants::DIFFUSION,
    text::MSG_DIFFUSION_LABEL,
    OneOf::named(text::MSG_DIFFUSION_NAMES),
)
.starting(constants::HIGH)
.short(text::MSG_DIFFUSION_SHOWN);
pub static LOW_FACTOR: SettingDeclaration<Whole> = keys::bounded(
    constants::LOW_FACTOR,
    text::MSG_LOW_FACTOR_LABEL,
    (-8, 4),
    marks::MSG_SIGNED_NUMBER_SHOWN,
)
.starting(-4)
.short(text::MSG_LOW_FACTOR_SHOWN);
pub static LOW_ROLLOFF: SettingDeclaration<Whole> =
    keys::gauge(constants::LOW_ROLLOFF, text::MSG_LOW_ROLLOFF_LABEL, (50, 500), Unit::Hertz)
        .starting(250)
        .short(text::MSG_LOW_ROLLOFF_SHOWN);
pub static HIGH_FACTOR: SettingDeclaration<Whole> = keys::bounded(
    constants::HIGH_FACTOR,
    text::MSG_HIGH_FACTOR_LABEL,
    (-8, 0),
    marks::MSG_SIGNED_NUMBER_SHOWN,
)
.starting(-4)
.short(text::MSG_HIGH_FACTOR_SHOWN);
pub static HIGH_ROLLOFF: SettingDeclaration<Whole> =
    keys::gauge(constants::HIGH_ROLLOFF, text::MSG_HIGH_ROLLOFF_LABEL, (1000, 8000), Unit::Hertz)
        .starting(5000)
        .short(text::MSG_HIGH_ROLLOFF_SHOWN);
pub static MIX: SettingDeclaration<Whole> = mix(START_MIX);

pub const ENTRY: Entry = Entry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: Offers::NOTHING,
    mix: Some(&MIX),
    editor: Editor::of::<Reverb2Effect>(),
    compiled,
    names: Reverb2Effect::names,
};

fn compiled(data: &Data, rate: f64) -> Kind {
    Kind::Reverb2(Box::new(Reverb2::compiled(&Reverb2Effect::from_data(data), rate)))
}
