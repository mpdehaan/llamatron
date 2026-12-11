// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Computer: a tone made by stepping a register of bits, from plain to wild.

pub mod settings;
mod sound;
pub mod text;
pub mod tones;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use self::settings::{Driver, GlitchTone};
pub use self::sound::*;
use crate::constants::spec;
use crate::{Layout, MatrixOffers, Part, Preset};

pub static TONE: SettingDeclaration<ChoiceKind<GlitchTone>> =
    SettingDeclaration::new(spec::TONE, text::MSG_TONE, ChoiceKind::named(&text::MSG_TONE_NAMES))
        .defaulting_to(GlitchTone::D);
pub static DRIVEN_BY: SettingDeclaration<ChoiceKind<Driver>> = SettingDeclaration::new(
    spec::DRIVEN_BY,
    text::MSG_DRIVEN_BY,
    ChoiceKind::named(&text::MSG_DRIVEN_BY_NAMES),
)
.defaulting_to(Driver::Off);

pub static GLITCH_COMPUTER: Part = Part {
    name: spec::GLITCH_COMPUTER,
    shown_name: text::MSG_GLITCH_COMPUTER_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[spec::PITCH, spec::TONE, spec::DRIVEN_BY, spec::GRAIN],
    },
    unhooks: &[],
};
