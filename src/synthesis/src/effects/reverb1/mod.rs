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
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::synths;

pub(crate) use self::settings::Reverb1Effect;
pub(crate) use self::sound::*;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, Unit};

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

pub(crate) static PROGRAM: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    constants::PROGRAM,
    shared::MSG_PROGRAM_LABEL,
    WordListKind::named(text::MSG_PROGRAM_NAMES),
)
.short(shared::MSG_PROGRAM_SHOWN);
pub(crate) static BASS: SettingDeclaration<WholeKind> =
    declared::gauge(constants::BASS, text::MSG_BASS_LABEL, DECAYS, Unit::TenthSeconds)
        .defaulting_to(30)
        .short(text::MSG_BASS_SHOWN);
pub(crate) static MID: SettingDeclaration<WholeKind> =
    declared::gauge(constants::MID, text::MSG_MID_LABEL, DECAYS, Unit::TenthSeconds)
        .defaulting_to(25)
        .short(text::MSG_MID_SHOWN);
pub(crate) static CROSSOVER: SettingDeclaration<WholeKind> =
    declared::gauge(constants::CROSSOVER, text::MSG_CROSSOVER_LABEL, FREQUENCIES, Unit::Hertz)
        .defaulting_to(500)
        .short(text::MSG_CROSSOVER_SHOWN);
pub(crate) static TREBLE_DECAY: SettingDeclaration<WholeKind> = declared::gauge(
    constants::TREBLE_DECAY,
    text::MSG_TREBLE_DECAY_LABEL,
    FREQUENCIES,
    Unit::Hertz,
)
.defaulting_to(5000)
.short(text::MSG_TREBLE_DECAY_SHOWN);
pub(crate) static DEPTH: SettingDeclaration<WholeKind> =
    declared::bounded(constants::DEPTH, text::MSG_DEPTH_LABEL, DEPTHS, synths::MSG_NUMBER_SHOWN)
        .defaulting_to(35)
        .short(text::MSG_DEPTH_SHOWN);
pub(crate) static PRE_DELAY: SettingDeclaration<WholeKind> =
    declared::milliseconds(constants::PRE_DELAY, shared::MSG_PRE_DELAY_LABEL, PRE_DELAYS)
        .defaulting_to(24)
        .short(shared::MSG_PRE_DELAY_SHOWN);
pub(crate) static DIFFUSION: SettingDeclaration<WholeKind> = declared::bounded(
    constants::DIFFUSION,
    shared::MSG_DIFFUSION_LABEL,
    DIFFUSIONS,
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(40)
.short(shared::MSG_DIFFUSION_SHOWN);
pub(crate) static MODE_ENHANCE: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(constants::MODE_ENHANCE, text::MSG_MODE_ENHANCE_LABEL, FlagKind)
        .defaulting_to(true)
        .short(text::MSG_MODE_ENHANCE_SHOWN);
pub(crate) static DECAY_OPTIMUM: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(constants::DECAY_OPTIMUM, text::MSG_DECAY_OPTIMUM_LABEL, FlagKind)
        .defaulting_to(true)
        .short(text::MSG_DECAY_OPTIMUM_SHOWN);
pub(crate) static MIX: SettingDeclaration<WholeKind> = mix(START_MIX);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<Reverb1Effect>(),
    compiled,
    names: Reverb1Effect::names,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Reverb1(Box::new(Reverb1::compiled(&Reverb1Effect::from_data(data), rate)))
}
