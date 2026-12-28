// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3: the acid bass's one oscillator, a saw or its square, tuned in half steps.

mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::marks;

use self::settings::AcidWave;
pub(crate) use self::sound::*;
use super::pictures::note;
use super::{
    built, no_techniques, tuned, Aliasing, GlideSupport, OscillatorCount, OscillatorEntry,
    Polyphony, Suitability, Tracking,
};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::{declared, MatrixOffers, Part};

/// How far the Tuning reaches either way, in half steps: an octave.
const MOST_TUNING: i64 = 12;

pub(crate) static ACID_WAVE: Setting<ChoiceKind<AcidWave>> = Setting::new(
    spec::ACID_WAVE,
    text::MSG_ACID_WAVE,
    ChoiceKind::named(text::MSG_ACID_ACID_WAVE_NAMES),
)
.defaulting_to(AcidWave::Saw);
pub(crate) static TUNING: Setting<WholeKind> = declared::bounded(
    spec::TUNING,
    text::MSG_TUNING,
    (-MOST_TUNING, MOST_TUNING),
    marks::MSG_SEMITONES_SHOWN,
);

pub(crate) static ACID: Part = Part {
    name: spec::OH3,
    shown_name: text::MSG_ACID_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: ACID.name,
    part: &ACID,
    build: built::<settings::Oh3Oscillators>,
    tuning: tuned::<settings::Oh3Oscillators>,
    editor: SavedObjectAccess::of::<settings::Oh3Oscillators>(),
    plays: Polyphony::OneVoice,
    count: OscillatorCount::One,
    range: Suitability::Bass,
    suggested_range: |_| Some(0..=127),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Offered,
    part_config: Some(&super::ONE_VOICE),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[note(MovedBy::Every)]),
    gain_decibels: 0.6,
    techniques: no_techniques,
};
