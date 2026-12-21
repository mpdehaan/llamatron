// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville: three oscillators, each at a footage or an LFO's speed, mixed with
//! noise, ring modulation and feedback, and drifting as its circuit warms.

pub(crate) mod oscillator;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use self::oscillator::AshevilleOscillatorSettings;
use self::settings::AshevilleModel;
pub(crate) use self::sound::*;
use super::{
    built, text as shared, tuned, Aliasing, GlideSupport, OscillatorEntry, Polyphony, Suitability,
    Tracking, FOOTAGES,
};
use crate::constants::spec;
use crate::synth::matrix::offered::{DestinationOffer, SourceOffer};
use crate::synth::matrix::{Destination, Source};
use crate::{declared, MatrixOffers, Part};

/// The footages Osc 3 offers, its low range, LO, as 0, first; Osc 1 and Osc 2 offer the oscillators' footages.
const LOW_RANGE_FOOTAGES: [i64; 6] = [LOW_RANGE, 32, 16, 8, 4, 2];
/// Osc 3's low range, for an LFO, stored as 0 among the footages.
pub(super) const LOW_RANGE: i64 = 0;
/// How far the oscillators drift where they start, in percent.
const STARTING_DRIFT: i64 = 30;

pub(crate) static MODEL: Setting<ChoiceKind<AshevilleModel>> = Setting::new(
    spec::MODEL,
    shared::MSG_MODEL,
    ChoiceKind::named(text::MSG_ASHEVILLE_MODEL_NAMES),
)
.defaulting_to(AshevilleModel::Classic);
pub(crate) static CHARACTER: Setting<ChoiceKind<Character>> = Setting::new(
    spec::CHARACTER,
    text::MSG_CHARACTER,
    ChoiceKind::named(text::MSG_ASHEVILLE_CHARACTER_NAMES),
)
.defaulting_to(Character::Warm);
/// Each oscillator's settings, Osc 1 to Osc 3.
pub(crate) static OSCILLATORS: [AshevilleOscillatorSettings; OSCILLATOR_COUNT] = [
    AshevilleOscillatorSettings::of(
        [
            (spec::OSC1_SPEED, text::MSG_OSC1_SPEED),
            (spec::OSC1_RATE, text::MSG_OSC1_RATE),
            (spec::OSC1_RANGE, text::MSG_OSC1_RANGE),
            (spec::OSC1_WAVE, text::MSG_OSC1_WAVE),
            (spec::OSC1_SHAPE, text::MSG_OSC1_SHAPE),
            (spec::OSC1_TUNE, text::MSG_OSC1_TUNE),
            (spec::OSC1_FINE, text::MSG_OSC1_FINE),
            (spec::OSC1_MIX, text::MSG_OSC1_MIX),
            (spec::OSC1_SUB, text::MSG_OSC1_SUB),
            (spec::OSC1_SUB_LEVEL, text::MSG_OSC1_SUB_LEVEL),
            (spec::OSC1_ON, text::MSG_OSC1_ON),
        ],
        (&FOOTAGES, text::MSG_ASHEVILLE_WAVE_NAMES),
        (16, Wave::Saw, 0, 80),
    ),
    AshevilleOscillatorSettings::of(
        [
            (spec::OSC2_SPEED, text::MSG_OSC2_SPEED),
            (spec::OSC2_RATE, text::MSG_OSC2_RATE),
            (spec::OSC2_RANGE, text::MSG_OSC2_RANGE),
            (spec::OSC2_WAVE, text::MSG_OSC2_WAVE),
            (spec::OSC2_SHAPE, text::MSG_OSC2_SHAPE),
            (spec::OSC2_TUNE, text::MSG_OSC2_TUNE),
            (spec::OSC2_FINE, text::MSG_OSC2_FINE),
            (spec::OSC2_MIX, text::MSG_OSC2_MIX),
            (spec::OSC2_SUB, text::MSG_OSC2_SUB),
            (spec::OSC2_SUB_LEVEL, text::MSG_OSC2_SUB_LEVEL),
            (spec::OSC2_ON, text::MSG_OSC2_ON),
        ],
        (&FOOTAGES, text::MSG_ASHEVILLE_WAVE_NAMES),
        (16, Wave::Saw, 8, 60),
    ),
    AshevilleOscillatorSettings::of(
        [
            (spec::OSC3_SPEED, text::MSG_OSC3_SPEED),
            (spec::OSC3_RATE, text::MSG_OSC3_RATE),
            (spec::OSC3_RANGE, text::MSG_OSC3_RANGE),
            (spec::OSC3_WAVE, text::MSG_OSC3_WAVE),
            (spec::OSC3_SHAPE, text::MSG_OSC3_SHAPE),
            (spec::OSC3_TUNE, text::MSG_OSC3_TUNE),
            (spec::OSC3_FINE, text::MSG_OSC3_FINE),
            (spec::OSC3_MIX, text::MSG_OSC3_MIX),
            (spec::OSC3_SUB, text::MSG_OSC3_SUB),
            (spec::OSC3_SUB_LEVEL, text::MSG_OSC3_SUB_LEVEL),
            (spec::OSC3_ON, text::MSG_OSC3_ON),
        ],
        (&LOW_RANGE_FOOTAGES, text::MSG_ASHEVILLE_OSC3_WAVE_NAMES),
        (32, Wave::Square, -5, 50),
    ),
];
pub(crate) static NOISE_LEVEL: Setting<WholeKind> =
    declared::percent(spec::NOISE_LEVEL, text::MSG_NOISE_LEVEL, 0);
pub(crate) static RING: Setting<WholeKind> = declared::percent(spec::RING, text::MSG_RING, 0);
pub(crate) static TUNE_SNAP: Setting<FlagKind> =
    Setting::new(spec::TUNE_SNAP, text::MSG_TUNE_SNAP, FlagKind);
pub(crate) static DRIFT: Setting<WholeKind> =
    declared::percent(spec::DRIFT, text::MSG_DRIFT, STARTING_DRIFT);
pub(crate) static FEEDBACK_ON: Setting<FlagKind> =
    Setting::new(spec::FEEDBACK_ON, text::MSG_FEEDBACK_ON, FlagKind);
pub(crate) static FEEDBACK: Setting<WholeKind> =
    declared::percent(spec::FEEDBACK, text::MSG_FEEDBACK, 0);

pub static ASHEVILLE: Part = Part {
    name: spec::ASHEVILLE,
    shown_name: text::MSG_ASHEVILLE_NAME,
    // Each of the three oscillators, to read and to move, in place of one oscillator's.
    offers: MatrixOffers {
        sources: &[
            SourceOffer::new(spec::OSC1, shared::MSG_OSC1_OFFER, Source::Osc(0)),
            SourceOffer::new(spec::OSC2, text::MSG_OSC2_OFFER, Source::Osc(1)),
            SourceOffer::new(spec::OSC3, text::MSG_OSC3_OFFER, Source::Osc(2)),
        ],
        destinations: &[
            DestinationOffer::new(
                spec::OSC1_PITCH,
                shared::MSG_OSC1_PITCH_OFFER,
                Destination::OscPitch(0),
            ),
            DestinationOffer::new(
                spec::OSC1_PULSE_WIDTH,
                text::MSG_OSC1_PULSE_WIDTH_OFFER,
                Destination::OscWidth(0),
            ),
            DestinationOffer::new(
                spec::OSC1_DETUNE,
                text::MSG_OSC1_DETUNE_OFFER,
                Destination::OscDetune(0),
            ),
            DestinationOffer::new(
                spec::OSC1_FINE,
                text::MSG_OSC1_FINE_OFFER,
                Destination::OscFine(0),
            ),
            DestinationOffer::new(
                spec::OSC2_PITCH,
                shared::MSG_OSC2_PITCH_OFFER,
                Destination::OscPitch(1),
            ),
            DestinationOffer::new(
                spec::OSC2_PULSE_WIDTH,
                text::MSG_OSC2_PULSE_WIDTH_OFFER,
                Destination::OscWidth(1),
            ),
            DestinationOffer::new(
                spec::OSC2_DETUNE,
                text::MSG_OSC2_DETUNE_OFFER,
                Destination::OscDetune(1),
            ),
            DestinationOffer::new(
                spec::OSC2_FINE,
                text::MSG_OSC2_FINE_OFFER,
                Destination::OscFine(1),
            ),
            DestinationOffer::new(
                spec::OSC3_PITCH,
                text::MSG_OSC3_PITCH_OFFER,
                Destination::OscPitch(2),
            ),
            DestinationOffer::new(
                spec::OSC3_PULSE_WIDTH,
                text::MSG_OSC3_PULSE_WIDTH_OFFER,
                Destination::OscWidth(2),
            ),
            DestinationOffer::new(
                spec::OSC3_DETUNE,
                text::MSG_OSC3_DETUNE_OFFER,
                Destination::OscDetune(2),
            ),
            DestinationOffer::new(
                spec::OSC3_FINE,
                text::MSG_OSC3_FINE_OFFER,
                Destination::OscFine(2),
            ),
            DestinationOffer::new(spec::OSC1_MIX, text::MSG_OSC1_MIX_OFFER, Destination::OscMix(0)),
            DestinationOffer::new(spec::OSC2_MIX, text::MSG_OSC2_MIX_OFFER, Destination::OscMix(1)),
            DestinationOffer::new(spec::OSC3_MIX, text::MSG_OSC3_MIX_OFFER, Destination::OscMix(2)),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: ASHEVILLE.name,
    part: &ASHEVILLE,
    build: built::<settings::AshevilleOscillators>,
    tuning: tuned::<settings::AshevilleOscillators>,
    editor: SavedObjectAccess::of::<settings::AshevilleOscillators>(),
    plays: Polyphony::OneVoice,
    range: Suitability::Any,
    suggested_range: Some(0..=127),
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Offered,
    part_config: Some(&super::ONE_VOICE),
    gain_decibels: 4.9,
};
