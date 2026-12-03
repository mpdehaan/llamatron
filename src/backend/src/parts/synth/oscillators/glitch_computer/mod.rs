// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Computer: a tone made by stepping a register of bits, from plain to wild.

mod sound;
pub mod texts;
pub mod tones;

use llamatron_names::spec;

pub use self::sound::*;
use super::grain::GRAIN;
use crate::parts::{Control, Layout, Offers, Part, Preset, Setting};

pub static TONE: Setting = Setting::new(
    spec::TONE,
    texts::MSG_TONE,
    Control::choice(&tones::LETTERS, &texts::MSG_TONE_NAMES),
    Preset::Text(spec::TONE_D),
);
pub static DRIVEN_BY: Setting = Setting::new(
    spec::DRIVEN_BY,
    texts::MSG_DRIVEN_BY,
    Control::choice(&tones::DRIVERS, &texts::MSG_DRIVEN_BY_NAMES),
    Preset::Text(spec::OFF),
);

pub static GLITCH_COMPUTER: Part = Part {
    name: spec::GLITCH_COMPUTER,
    shown_name: texts::MSG_GLITCH_COMPUTER_NAME,
    settings: &[&TONE, &DRIVEN_BY, &GRAIN],
    layout: Layout::InOrder,
    starts_on: &[(spec::VOICES, Preset::Whole(1))],
    changes: &[],
    offers: Offers {
        sources: &[spec::OSC],
        destinations: &[spec::PITCH, spec::TONE, spec::DRIVEN_BY, spec::GRAIN],
    },
    unhooks: &[],
};
