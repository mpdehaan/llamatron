// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum: a drum machine of its own sounds in place of the oscillators, its machine's knobs drawn by the tab.

pub(crate) mod part_config;
mod presets;
mod settings;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;

pub use self::settings::DrumOscillators;
use super::{
    no_techniques, untuned, Aliasing, CompiledOscillators, GlideSupport, OscillatorCount,
    OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::spec;
use crate::{drums, MatrixOffers, Part};

pub(crate) static DRUM: Part = Part {
    name: spec::DRUM,
    shown_name: text::MSG_DRUM_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: DRUM.name,
    part: &DRUM,
    build: |_spec, _rate| CompiledOscillators::Silent,
    tuning: untuned,
    editor: SavedObjectAccess::of::<DrumOscillators>(),
    plays: Polyphony::Hits,
    count: OscillatorCount::None,
    range: Suitability::Drum,
    suggested_range: |_| None,
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&part_config::PART_CONFIG),
    presets: presets::PRESETS,
    pictures: drums::pictures::PLAN,
    gain_decibels: -0.6,
    techniques: no_techniques,
};
