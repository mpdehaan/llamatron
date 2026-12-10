// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Multimode: one filter as a low-pass, a band-pass, a high-pass or a notch.

mod settings;
mod sound;

pub use self::settings::MultimodeFilter;
pub use self::sound::*;
use super::{text, CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::constants::spec;
use crate::{Control, Layout, Offers, Part, Preset, Setting};

pub static MODE: Setting = Setting::new(
    spec::MODE,
    text::MSG_MODE,
    Control::choice(&[spec::BAND, spec::HIGH, spec::LOW, spec::NOTCH], &text::MSG_MULTIMODE_MODES),
    Preset::Text(spec::LOW),
);

pub static MULTIMODE: Part = Part {
    name: spec::MULTIMODE,
    shown_name: text::MSG_MULTIMODE_NAME,
    settings: &[&CUTOFF, &RESONANCE, &MODE, &ENV_AMOUNT, &KEY_TRACK, &DRIVE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
