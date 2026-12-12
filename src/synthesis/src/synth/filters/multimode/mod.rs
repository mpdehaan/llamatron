// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode: one filter as a low-pass, a band-pass, a high-pass or a notch.

mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub(crate) use self::settings::MultimodeFilter;
pub(crate) use self::sound::*;
use super::FilterMode;
use crate::constants::spec;
use crate::synth::text as synth_text;
use crate::{MatrixOffers, Part};

pub(crate) static MODE: SettingDeclaration<ChoiceKind<FilterMode>> = SettingDeclaration::new(
    spec::MODE,
    synth_text::MSG_MODE,
    ChoiceKind::named(text::MSG_MULTIMODE_MODES),
)
.defaulting_to(FilterMode::Low);

pub(crate) static MULTIMODE: Part = Part {
    name: spec::MULTIMODE,
    shown_name: text::MSG_MULTIMODE_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
