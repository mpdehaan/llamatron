// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum: a drum machine of its own sounds in place of the oscillators, its machine's knobs drawn by the tab.

pub mod preset;
mod settings;

pub use self::settings::DrumOscillators;
use super::text;
use crate::constants::spec;
use crate::{Layout, Part};

pub static DRUM: Part = Part {
    name: spec::DRUM,
    shown_name: text::MSG_DRUM_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    offers: super::ONE_OSCILLATOR,
    unhooks: &[],
};
