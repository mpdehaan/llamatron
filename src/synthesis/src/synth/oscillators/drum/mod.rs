// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum: a drum machine of its own sounds in place of the oscillators, its machine's knobs drawn by the tab.

pub(crate) mod part_config;
mod settings;
pub(crate) mod text;

pub use self::settings::DrumOscillators;
use crate::constants::spec;
use crate::Part;

pub(crate) static DRUM: Part = Part {
    name: spec::DRUM,
    shown_name: text::MSG_DRUM_NAME,
    offers: super::offers::ONE_OSCILLATOR,
    unhooks: &[],
};
