// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode: one filter as a low-pass, a band-pass, a high-pass or a notch.

mod settings;
mod sound;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

pub use self::settings::MultimodeFilter;
pub use self::sound::*;
use super::{text, FilterMode};
use crate::constants::spec;
use crate::{Layout, MatrixOffers, Part};

pub static MODE: SettingDeclaration<ChoiceKind<FilterMode>> = SettingDeclaration::new(
    spec::MODE,
    text::MSG_MODE,
    ChoiceKind::named(text::MSG_MULTIMODE_MODES),
)
.defaulting_to(FilterMode::Low);

pub static MULTIMODE: Part = Part {
    name: spec::MULTIMODE,
    shown_name: text::MSG_MULTIMODE_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};
