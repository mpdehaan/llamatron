// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rotary: a speaker cabinet with a turning horn and a turning drum, heard by two microphones.

pub mod constants;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::format::Zone;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::RotaryEffect;
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::effects::knobs::{Knob, KnobOffer};
use crate::effects::{mix, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// The speeds the cabinet's switch stands at, each shown by its word.
const SPEED_ZONES: [Zone; 3] = [
    Zone::from(constants::STOP, text::MSG_STOP_SHOWN),
    Zone::from(constants::SLOW, text::MSG_SLOW_SHOWN),
    Zone::from(constants::FAST, text::MSG_FAST_SHOWN),
];

pub(crate) static SPEED: SettingDeclaration<WholeKind> =
    declared::zoned(constants::SPEED, text::MSG_SPEED_LABEL, constants::FAST, &SPEED_ZONES)
        .defaulting_to(constants::SLOW)
        .short(text::MSG_SPEED_SHOWN);
pub(crate) static DRUM_SPEED: SettingDeclaration<ChoiceKind<DrumSpeed>> = SettingDeclaration::new(
    constants::DRUM_SPEED,
    text::MSG_DRUM_SPEED_LABEL,
    ChoiceKind::named(text::MSG_DRUM_SPEED_NAMES),
)
.short(text::MSG_DRUM_SPEED_SHOWN);
/// How quickly the rotors change speed: at its middle the cabinet's own times, quicker above, slower below.
pub(crate) static ACCELERATION: SettingDeclaration<WholeKind> =
    declared::percent(constants::ACCELERATION, text::MSG_ACCELERATION_LABEL, 50)
        .short(text::MSG_ACCELERATION_SHOWN);
pub(crate) static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(constants::DRIVE, text::MSG_DRIVE_LABEL, 20).short(text::MSG_DRIVE_SHOWN);
pub(crate) static DISTANCE: SettingDeclaration<WholeKind> =
    declared::percent(constants::DISTANCE, text::MSG_DISTANCE_LABEL, 40)
        .short(text::MSG_DISTANCE_SHOWN);
pub(crate) static WIDTH: SettingDeclaration<WholeKind> =
    declared::percent(constants::WIDTH, text::MSG_WIDTH_LABEL, 70).short(text::MSG_WIDTH_SHOWN);
pub(crate) static BALANCE: SettingDeclaration<WholeKind> =
    declared::signed_percent(constants::BALANCE, text::MSG_BALANCE_LABEL)
        .short(text::MSG_BALANCE_SHOWN);
pub(crate) static MIX: SettingDeclaration<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: spec::ROTARY,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    knobs: &[KnobOffer { word: spec::BLOCK_SPEED, setting: &SPEED, knob: Knob::Speed }],
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<RotaryEffect>(),
    compiled,
    names: RotaryEffect::names,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Rotary(Box::new(Rotary::compiled(&RotaryEffect::from_data(data), rate)))
}
