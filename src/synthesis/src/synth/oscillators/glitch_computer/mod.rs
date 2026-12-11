// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Computer: a tone made by stepping a register of bits, from plain to wild.

pub mod settings;
mod sound;
pub mod text;
pub mod tones;

use llamatron_core::editing::word::ClosedSet;

use self::settings::{Driver, GlitchTone};
pub use self::sound::*;
use super::grain::GRAIN;
use crate::constants::spec;
use crate::{Control, Layout, MatrixOffers, Part, Preset, Setting};

pub static TONE: Setting = Setting::new(
    spec::TONE,
    text::MSG_TONE,
    Control::choice(GlitchTone::WORDS, &text::MSG_TONE_NAMES),
    Preset::Text(spec::TONE_D),
);
pub static DRIVEN_BY: Setting = Setting::new(
    spec::DRIVEN_BY,
    text::MSG_DRIVEN_BY,
    Control::choice(Driver::WORDS, &text::MSG_DRIVEN_BY_NAMES),
    Preset::Text(spec::OFF),
);

pub static GLITCH_COMPUTER: Part = Part {
    name: spec::GLITCH_COMPUTER,
    shown_name: text::MSG_GLITCH_COMPUTER_NAME,
    settings: &[&TONE, &DRIVEN_BY, &GRAIN],
    layout: Layout::Object,
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    offers: MatrixOffers {
        sources: &[spec::OSC],
        destinations: &[spec::PITCH, spec::TONE, spec::DRIVEN_BY, spec::GRAIN],
    },
    unhooks: &[],
};
