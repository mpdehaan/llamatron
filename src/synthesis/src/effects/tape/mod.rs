// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tape: a reel-to-reel's saturation, its head bump and its top, at three speeds.

mod bump;
pub mod constants;
mod hiss;
mod magnetic;
mod settings;
mod side;
mod sound;
pub mod text;
mod wear;

use llamatron_core::data::Data;
use llamatron_core::editing::described::Described;
use llamatron_core::editing::edited::{Edited, Editor};
use llamatron_core::editing::kinds::choice::Choice;
use llamatron_core::editing::kinds::flag::Flag;
use llamatron_core::editing::kinds::whole::Whole;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub use self::settings::{TapeEffect, TapeSpeed};
pub use self::side::TapeSample;
pub use self::sound::*;
use crate::effects::{mix, Entry, Kind};
use crate::{keys, Offers, FULL_PERCENT};

/// How hard the tape is pushed, and how much its head bump lifts, as it starts, in percent.
const HALF: i64 = FULL_PERCENT / 2;
/// How rough the tape's surface starts, in percent.
const STARTING_ASPERITY: i64 = 25;

pub static DRIVE: SettingDeclaration<Whole> =
    keys::percent(constants::DRIVE, text::MSG_DRIVE_LABEL, HALF).short(text::MSG_DRIVE_SHOWN);
pub static SPEED: SettingDeclaration<Choice<TapeSpeed>> = SettingDeclaration::new(
    constants::SPEED,
    text::MSG_SPEED_LABEL,
    Choice::named(text::MSG_SPEED_NAMES),
)
.starting(TapeSpeed::Middle)
.short(text::MSG_SPEED_SHOWN);
pub static BUMP: SettingDeclaration<Whole> =
    keys::percent(constants::BUMP, text::MSG_BUMP_LABEL, HALF).short(text::MSG_BUMP_SHOWN);
/// Whether a mono sound reaching the tape becomes stereo, its two tracks each with parts and noises of its own.
pub static STEREO: SettingDeclaration<Flag> =
    SettingDeclaration::new(constants::STEREO, text::MSG_STEREO_LABEL, Flag)
        .short(text::MSG_STEREO_SHOWN);
pub static WOW: SettingDeclaration<Whole> =
    keys::percent(constants::WOW, text::MSG_WOW_LABEL, 0).short(text::MSG_WOW_SHOWN);
pub static FLUTTER: SettingDeclaration<Whole> =
    keys::percent(constants::FLUTTER, text::MSG_FLUTTER_LABEL, 0).short(text::MSG_FLUTTER_SHOWN);
pub static ASPERITY: SettingDeclaration<Whole> =
    keys::percent(constants::ASPERITY, text::MSG_ASPERITY_LABEL, STARTING_ASPERITY)
        .short(text::MSG_ASPERITY_SHOWN);
pub static HISS: SettingDeclaration<Whole> =
    keys::percent(constants::HISS, text::MSG_HISS_LABEL, 0).short(text::MSG_HISS_SHOWN);
pub static WEAR: SettingDeclaration<Whole> =
    keys::percent(constants::WEAR, text::MSG_WEAR_LABEL, 0).short(text::MSG_WEAR_SHOWN);
pub static DROPOUTS: SettingDeclaration<Whole> =
    keys::percent(constants::DROPOUTS, text::MSG_DROPOUTS_LABEL, 0).short(text::MSG_DROPOUTS_SHOWN);
pub static MIX: SettingDeclaration<Whole> = mix(FULL_PERCENT);

pub const ENTRY: Entry = Entry {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    offers: Offers::NOTHING,
    mix: Some(&MIX),
    editor: Editor::of::<TapeEffect>(),
    compiled,
    names: TapeEffect::names,
};

fn compiled(data: &Data, rate: f64) -> Kind {
    Kind::Tape(Box::new(Tape::compiled(&TapeEffect::from_data(data), rate)))
}
