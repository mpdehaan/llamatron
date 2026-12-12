// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape: a reel-to-reel's saturation, its head bump and its top, at three speeds.

mod bump;
pub(crate) mod constants;
mod hiss;
mod magnetic;
mod settings;
mod side;
mod sound;
pub(crate) mod text;
mod wear;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::{TapeEffect, TapeSpeed};
pub(crate) use self::side::TapeSample;
pub(crate) use self::sound::*;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// How hard the tape is pushed, and how much its head bump lifts, as it starts, in percent.
const HALF: i64 = FULL_PERCENT / 2;
/// How rough the tape's surface starts, in percent.
const STARTING_ASPERITY: i64 = 25;

pub(crate) static DRIVE: SettingDeclaration<WholeKind> =
    declared::percent(constants::DRIVE, shared::MSG_DRIVE_LABEL, HALF)
        .short(shared::MSG_DRIVE_SHOWN);
pub(crate) static SPEED: SettingDeclaration<ChoiceKind<TapeSpeed>> = SettingDeclaration::new(
    constants::SPEED,
    shared::MSG_SPEED_LABEL,
    ChoiceKind::named(text::MSG_SPEED_NAMES),
)
.defaulting_to(TapeSpeed::Middle)
.short(shared::MSG_SPEED_SHOWN);
pub(crate) static BUMP: SettingDeclaration<WholeKind> =
    declared::percent(constants::BUMP, text::MSG_BUMP_LABEL, HALF).short(text::MSG_BUMP_SHOWN);
/// Whether a mono sound reaching the tape becomes stereo, its two tracks each with parts and noises of its own.
pub(crate) static STEREO: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(constants::STEREO, shared::MSG_STEREO_LABEL, FlagKind)
        .short(shared::MSG_STEREO_SHOWN);
pub(crate) static WOW: SettingDeclaration<WholeKind> =
    declared::percent(constants::WOW, shared::MSG_WOW_LABEL, 0).short(shared::MSG_WOW_SHOWN);
pub(crate) static FLUTTER: SettingDeclaration<WholeKind> =
    declared::percent(constants::FLUTTER, shared::MSG_FLUTTER_LABEL, 0)
        .short(shared::MSG_FLUTTER_SHOWN);
pub(crate) static ASPERITY: SettingDeclaration<WholeKind> =
    declared::percent(constants::ASPERITY, text::MSG_ASPERITY_LABEL, STARTING_ASPERITY)
        .short(text::MSG_ASPERITY_SHOWN);
pub(crate) static HISS: SettingDeclaration<WholeKind> =
    declared::percent(constants::HISS, text::MSG_HISS_LABEL, 0).short(text::MSG_HISS_SHOWN);
pub(crate) static WEAR: SettingDeclaration<WholeKind> =
    declared::percent(constants::WEAR, text::MSG_WEAR_LABEL, 0).short(text::MSG_WEAR_SHOWN);
pub(crate) static DROPOUTS: SettingDeclaration<WholeKind> =
    declared::percent(constants::DROPOUTS, text::MSG_DROPOUTS_LABEL, 0)
        .short(text::MSG_DROPOUTS_SHOWN);
pub(crate) static MIX: SettingDeclaration<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<TapeEffect>(),
    compiled,
    names: TapeEffect::names,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::Tape(Box::new(Tape::compiled(&TapeEffect::from_data(data), rate)))
}
