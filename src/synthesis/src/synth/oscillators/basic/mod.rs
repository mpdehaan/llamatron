// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic: one plain wave, its Wave, Detune, Fine and Level in a column of its own.

pub(crate) mod oscillator;
pub(crate) mod part_config;
mod presets;
pub(crate) mod settings;
mod sound;
pub mod text;

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use self::oscillator::OscillatorWave;
pub(crate) use self::sound::*;
use super::pictures::note;
use super::{
    detuning, no_techniques, offers, text as shared, untuned, Aliasing, GlideSupport,
    OscillatorCount, OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::settings::MAX_VOICES;
use crate::{declared, MatrixOffers, Part, FULL_PERCENT};

/// How many of its oscillators Basic plays: its first alone, a set from before it had one keeping only that.
pub(crate) const PLAYED: usize = 1;
/// The number of the oscillator the page shows, counted from 1: the first, the one Basic plays.
pub(crate) const SHOWN_NUMBER: usize = 1;

/// Each oscillator's Wave, off where it is left out.
pub(crate) static WAVEFORM: Setting<ChoiceKind<OscillatorWave>> = Setting::new(
    spec::WAVEFORM,
    text::MSG_OSCILLATOR_HEADING,
    ChoiceKind::named(text::MSG_WAVEFORM_NAMES),
)
.short(shared::MSG_SHORT_WAVE);
pub(crate) static DETUNE: Setting<WholeKind> =
    detuning::detune(text::MSG_OSCILLATOR_DETUNE).short(text::MSG_SHORT_DETUNE);
pub(crate) static FINE: Setting<WholeKind> =
    detuning::fine(text::MSG_OSCILLATOR_FINE).short(shared::MSG_SHORT_FINE);
/// Each oscillator's Level in percent, full where it is left out.
pub(crate) static LEVEL: Setting<WholeKind> =
    declared::percent(spec::LEVEL, text::MSG_OSCILLATOR_LEVEL, FULL_PERCENT)
        .short(text::MSG_SHORT_LEVEL);

pub static BASIC: Part = Part {
    name: spec::BASIC,
    shown_name: text::MSG_BASIC_NAME,
    // Its pulse's width and its Level, each of all it has and of its one oscillator.
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            offers::PULSE_WIDTH,
            offers::ONE_OSCILLATOR_PULSE_WIDTH,
            DestinationOffer::new(spec::LEVEL, text::MSG_LEVEL_OFFER, Destination::Level),
            DestinationOffer::new(
                spec::OSC1_LEVEL,
                shared::MSG_OSC1_LEVEL_OFFER,
                Destination::Level,
            ),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: BASIC.name,
    part: &BASIC,
    build: |spec, _rate| compiled(&settings::BasicOscillators::from_data(spec)),
    tuning: untuned,
    editor: settings::EDITOR,
    plays: Polyphony::Voices(MAX_VOICES),
    count: OscillatorCount::One,
    range: Suitability::Any,
    suggested_range: |_| Some(0..=120),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Offered,
    part_config: Some(&part_config::PART_CONFIG),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[note(MovedBy::Every)]),
    gain_decibels: -3.8,
    techniques: no_techniques,
};
