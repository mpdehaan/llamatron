// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 2: rooms and plates, dense and smooth from their first moment.

pub(crate) mod constants;
mod programs;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::{marks, synths};

pub(crate) use self::settings::{HallDiffusion, Reverb2Effect, Reverb2Program};
pub(crate) use self::sound::*;
use crate::effects::pictures::tail;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::pictures::{MovedBy, PicturePlan};
use crate::{declared, MatrixOffers, Unit};

const START_MIX: i64 = 30;
/// The shortest decay of every program, in tenths of a second.
const SHORTEST_DECAY: i64 = 2;

/// A program's decay in tenths of a second, from the shortest to its longest.
const fn tenth_seconds(name: &'static str, longest: i64, start: i64) -> Setting<WholeKind> {
    declared::gauge(name, text::MSG_DECAY_LABEL, (SHORTEST_DECAY, longest), Unit::TenthSeconds)
        .defaulting_to(start)
        .short(text::MSG_DECAY_SHOWN)
}

pub(crate) static PROGRAM: Setting<ChoiceKind<Reverb2Program>> = Setting::new(
    constants::PROGRAM,
    shared::MSG_PROGRAM_LABEL,
    ChoiceKind::named(text::MSG_PROGRAM_NAMES),
)
.short(shared::MSG_PROGRAM_SHOWN);
pub(crate) static HALL_DECAY: Setting<WholeKind> = tenth_seconds(constants::HALL_DECAY, 300, 30);
pub(crate) static DECAY: Setting<WholeKind> = tenth_seconds(constants::DECAY, 100, 30);
pub(crate) static DENSE_DECAY: Setting<WholeKind> = tenth_seconds(constants::DENSE_DECAY, 1000, 25);
pub(crate) static HALL_PRE_DELAY: Setting<WholeKind> =
    declared::milliseconds(constants::HALL_PRE_DELAY, shared::MSG_PRE_DELAY_LABEL, (1, 250))
        .defaulting_to(25)
        .short(shared::MSG_PRE_DELAY_SHOWN);
pub(crate) static PRE_DELAY: Setting<WholeKind> =
    declared::milliseconds(constants::PRE_DELAY, shared::MSG_PRE_DELAY_LABEL, (0, 999))
        .short(shared::MSG_PRE_DELAY_SHOWN);
pub(crate) static HALL_POSITION: Setting<WholeKind> = declared::bounded(
    constants::HALL_POSITION,
    text::MSG_POSITION_LABEL,
    (1, 14),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(10)
.short(text::MSG_POSITION_SHOWN);
pub(crate) static POSITION: Setting<WholeKind> = declared::bounded(
    constants::POSITION,
    text::MSG_POSITION_LABEL,
    (1, 7),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(5)
.short(text::MSG_POSITION_SHOWN);
pub(crate) static DIFFUSION: Setting<ChoiceKind<HallDiffusion>> = Setting::new(
    constants::DIFFUSION,
    shared::MSG_DIFFUSION_LABEL,
    ChoiceKind::named(text::MSG_DIFFUSION_NAMES),
)
.defaulting_to(HallDiffusion::High)
.short(shared::MSG_DIFFUSION_SHOWN);
pub(crate) static LOW_FACTOR: Setting<WholeKind> = declared::bounded(
    constants::LOW_FACTOR,
    text::MSG_LOW_FACTOR_LABEL,
    (-8, 4),
    marks::MSG_SIGNED_NUMBER_SHOWN,
)
.defaulting_to(-4)
.short(text::MSG_LOW_FACTOR_SHOWN);
pub(crate) static LOW_ROLLOFF: Setting<WholeKind> =
    declared::gauge(constants::LOW_ROLLOFF, text::MSG_LOW_ROLLOFF_LABEL, (50, 500), Unit::Hertz)
        .defaulting_to(250)
        .short(text::MSG_LOW_ROLLOFF_SHOWN);
pub(crate) static HIGH_FACTOR: Setting<WholeKind> = declared::bounded(
    constants::HIGH_FACTOR,
    text::MSG_HIGH_FACTOR_LABEL,
    (-8, 0),
    marks::MSG_SIGNED_NUMBER_SHOWN,
)
.defaulting_to(-4)
.short(text::MSG_HIGH_FACTOR_SHOWN);
pub(crate) static HIGH_ROLLOFF: Setting<WholeKind> = declared::gauge(
    constants::HIGH_ROLLOFF,
    text::MSG_HIGH_ROLLOFF_LABEL,
    (1000, 8000),
    Unit::Hertz,
)
.defaulting_to(5000)
.short(text::MSG_HIGH_ROLLOFF_SHOWN);
pub(crate) static MIX: Setting<WholeKind> = mix(START_MIX);

/// How it is drawn.
pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[tail(
    MovedBy::EveryBut(const { &[HALL_POSITION.id(), POSITION.id(), MIX.id()] }),
    |inputs| tail_of(&Reverb2Effect::from_data(inputs.part)),
)]);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<Reverb2Effect>(),
    compiled,
    pictures: PICTURES,
    gain_decibels: 2.1,
    made_for: None,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Reverb2(Box::new(Reverb2::compiled(&Reverb2Effect::from_data(data), rate)))
}
