// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Computer: a tone made by stepping a register of bits, from plain to wild.

pub(crate) mod settings;
mod sound;
pub(crate) mod text;
pub(crate) mod tones;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use self::settings::{Driver, GlitchTone};
pub(crate) use self::sound::*;
use crate::constants::spec;
use crate::{MatrixOffers, Part};

pub(crate) static TONE: SettingDeclaration<ChoiceKind<GlitchTone>> =
    SettingDeclaration::new(spec::TONE, text::MSG_TONE, ChoiceKind::named(&text::MSG_TONE_NAMES))
        .defaulting_to(GlitchTone::D);
pub(crate) static DRIVEN_BY: SettingDeclaration<ChoiceKind<Driver>> = SettingDeclaration::new(
    spec::DRIVEN_BY,
    text::MSG_DRIVEN_BY,
    ChoiceKind::named(&text::MSG_DRIVEN_BY_NAMES),
)
.defaulting_to(Driver::Off);

pub(crate) static GLITCH_COMPUTER: Part = Part {
    name: spec::GLITCH_COMPUTER,
    shown_name: text::MSG_GLITCH_COMPUTER_NAME,
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[spec::PITCH, spec::TONE, spec::DRIVEN_BY, spec::GRAIN],
    },
    unhooks: &[],
};
