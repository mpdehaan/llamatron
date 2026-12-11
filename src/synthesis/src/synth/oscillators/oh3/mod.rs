// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3: the acid bass's one oscillator, a saw or its square, tuned in half steps.

pub mod preset;
pub mod settings;
mod sound;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::marks;

use self::settings::AcidWave;
pub use self::sound::*;
use super::text;
use crate::constants::spec;
use crate::{declared, Layout, Part};

/// How far the Tuning reaches either way, in half steps: an octave.
const MOST_TUNING: i64 = 12;

pub static ACID_WAVE: SettingDeclaration<ChoiceKind<AcidWave>> = SettingDeclaration::new(
    spec::ACID_WAVE,
    text::MSG_ACID_WAVE,
    ChoiceKind::named(text::MSG_ACID_ACID_WAVE_NAMES),
)
.defaulting_to(AcidWave::Saw);
pub static TUNING: SettingDeclaration<WholeKind> = declared::bounded(
    spec::TUNING,
    text::MSG_TUNING,
    (-MOST_TUNING, MOST_TUNING),
    marks::MSG_SEMITONES_SHOWN,
);

pub static ACID: Part = Part {
    name: spec::OH3,
    shown_name: text::MSG_ACID_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
