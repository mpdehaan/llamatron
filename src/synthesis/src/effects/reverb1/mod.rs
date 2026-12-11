// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 1: halls and plates of small wandering tanks, at 20 kHz.

mod arithmetic;
mod chorus;
pub mod constants;
mod converter;
mod filters;
mod machine_settings;
mod programs;
mod settings;
mod sound;
mod tank;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::Described;
use llamatron_core::editing::edited::{Edited, Editor};
use llamatron_core::editing::kinds::flag::Flag;
use llamatron_core::editing::kinds::one_of::OneOf;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::synths;

pub use self::settings::Reverb1Effect;
pub use self::sound::*;
use crate::effects::{mix, Entry, Kind};
use crate::{keys, Offers, Unit};

/// The machine's own rate.
const INNER_RATE: f64 = 20_000.0;
/// The longest pre-delay, in samples at that rate.
const LONGEST_PRE_DELAY: usize = 2_000;
const START_MIX: i64 = 30;
const DECAYS: (i64, i64) = (2, 700);
const FREQUENCIES: (i64, i64) = (100, 10_900);
const DEPTHS: (i64, i64) = (0, 71);
const PRE_DELAYS: (i64, i64) = (0, 100);
const DIFFUSIONS: (i64, i64) = (1, 63);

pub static PROGRAM: SettingDeclaration<OneOf> = SettingDeclaration::new(
    constants::PROGRAM,
    text::MSG_PROGRAM_LABEL,
    OneOf::named(text::MSG_PROGRAM_NAMES),
)
.short(text::MSG_PROGRAM_SHOWN);
pub static BASS: SettingDeclaration<Whole> =
    keys::gauge(constants::BASS, text::MSG_BASS_LABEL, DECAYS, Unit::TenthSeconds)
        .starting(30)
        .short(text::MSG_BASS_SHOWN);
pub static MID: SettingDeclaration<Whole> =
    keys::gauge(constants::MID, text::MSG_MID_LABEL, DECAYS, Unit::TenthSeconds)
        .starting(25)
        .short(text::MSG_MID_SHOWN);
pub static CROSSOVER: SettingDeclaration<Whole> =
    keys::gauge(constants::CROSSOVER, text::MSG_CROSSOVER_LABEL, FREQUENCIES, Unit::Hertz)
        .starting(500)
        .short(text::MSG_CROSSOVER_SHOWN);
pub static TREBLE_DECAY: SettingDeclaration<Whole> =
    keys::gauge(constants::TREBLE_DECAY, text::MSG_TREBLE_DECAY_LABEL, FREQUENCIES, Unit::Hertz)
        .starting(5000)
        .short(text::MSG_TREBLE_DECAY_SHOWN);
pub static DEPTH: SettingDeclaration<Whole> =
    keys::bounded(constants::DEPTH, text::MSG_DEPTH_LABEL, DEPTHS, synths::MSG_NUMBER_SHOWN)
        .starting(35)
        .short(text::MSG_DEPTH_SHOWN);
pub static PRE_DELAY: SettingDeclaration<Whole> =
    keys::milliseconds(constants::PRE_DELAY, text::MSG_PRE_DELAY_LABEL, PRE_DELAYS)
        .starting(24)
        .short(text::MSG_PRE_DELAY_SHOWN);
pub static DIFFUSION: SettingDeclaration<Whole> = keys::bounded(
    constants::DIFFUSION,
    text::MSG_DIFFUSION_LABEL,
    DIFFUSIONS,
    synths::MSG_NUMBER_SHOWN,
)
.starting(40)
.short(text::MSG_DIFFUSION_SHOWN);
pub static MODE_ENHANCE: SettingDeclaration<Flag> =
    SettingDeclaration::new(constants::MODE_ENHANCE, text::MSG_MODE_ENHANCE_LABEL, Flag)
        .starting(true)
        .short(text::MSG_MODE_ENHANCE_SHOWN);
pub static DECAY_OPTIMUM: SettingDeclaration<Flag> =
    SettingDeclaration::new(constants::DECAY_OPTIMUM, text::MSG_DECAY_OPTIMUM_LABEL, Flag)
        .starting(true)
        .short(text::MSG_DECAY_OPTIMUM_SHOWN);
pub static MIX: SettingDeclaration<Whole> = mix(START_MIX);

pub const ENTRY: Entry = Entry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: Offers::NOTHING,
    mix: Some(&MIX),
    editor: Editor::of::<Reverb1Effect>(),
    compiled,
    names: Reverb1Effect::names,
};

fn compiled(data: &Data, rate: f64) -> Kind {
    Kind::Reverb1(Box::new(Reverb1::compiled(&Reverb1Effect::from_data(data), rate)))
}
