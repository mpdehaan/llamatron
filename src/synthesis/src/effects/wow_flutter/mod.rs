// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Wow & Flutter: the pitch of an unsteady tape machine.

pub(crate) mod constants;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::{TapeMachine, WowFlutterEffect};
pub(crate) use self::sound::*;
use crate::effects::{mix, text as shared, CompiledEffect, EffectEntry};
use crate::{declared, MatrixOffers, FULL_PERCENT};

/// How much the larger and the smaller movements start swaying the tape, in percent.
const HALF: i64 = FULL_PERCENT / 2;
const SOME: i64 = 30;

pub(crate) static MACHINE: SettingDeclaration<ChoiceKind<TapeMachine>> = SettingDeclaration::new(
    constants::MACHINE,
    text::MSG_MACHINE_LABEL,
    ChoiceKind::named(text::MSG_MACHINE_NAMES),
)
.defaulting_to(TapeMachine::Cassette)
.short(text::MSG_MACHINE_SHOWN);
pub(crate) static WOW: SettingDeclaration<WholeKind> =
    declared::percent(constants::WOW, shared::MSG_WOW_LABEL, HALF).short(shared::MSG_WOW_SHOWN);
pub(crate) static FLUTTER: SettingDeclaration<WholeKind> =
    declared::percent(constants::FLUTTER, shared::MSG_FLUTTER_LABEL, SOME)
        .short(shared::MSG_FLUTTER_SHOWN);
pub(crate) static UNEVEN: SettingDeclaration<WholeKind> =
    declared::percent(constants::UNEVEN, text::MSG_UNEVEN_LABEL, HALF)
        .short(text::MSG_UNEVEN_SHOWN);
pub(crate) static DRIFT: SettingDeclaration<WholeKind> =
    declared::percent(constants::DRIFT, text::MSG_DRIFT_LABEL, SOME).short(text::MSG_DRIFT_SHOWN);
pub(crate) static SCRAPE: SettingDeclaration<WholeKind> =
    declared::percent(constants::SCRAPE, text::MSG_SCRAPE_LABEL, SOME)
        .short(text::MSG_SCRAPE_SHOWN);
pub(crate) static CATCHES: SettingDeclaration<WholeKind> =
    declared::percent(constants::CATCHES, text::MSG_CATCHES_LABEL, SOME)
        .short(text::MSG_CATCHES_SHOWN);
pub(crate) static STEREO: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(constants::STEREO, shared::MSG_STEREO_LABEL, FlagKind)
        .defaulting_to(true)
        .short(shared::MSG_STEREO_SHOWN);
pub(crate) static MIX: SettingDeclaration<WholeKind> = mix(FULL_PERCENT);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<WowFlutterEffect>(),
    compiled,
    names: WowFlutterEffect::names,
};

fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    CompiledEffect::WowFlutter(Box::new(WowFlutter::compiled(
        &WowFlutterEffect::from_data(data),
        rate,
    )))
}
