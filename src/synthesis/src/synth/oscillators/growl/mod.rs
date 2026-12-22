// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl: two oscillators, each five fixed waves from one ramp, Osc 2 detuned and
//! frequency-modulating Osc 1, mixed with noise into the filter by an op-amp that bends a loud sum into its uneven
//! rails.

pub mod constants;
mod mixer;
mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;
mod wave;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;

pub(crate) use self::sound::*;
use self::wave::GrowlWave;
use super::{
    built, offers, text as shared, tuned, type_move, Aliasing, GlideSupport, OscillatorCount,
    OscillatorEntry, Polyphony, Suitability, Tracking, FOOTAGES, NOTE_FOOTAGE,
};
use crate::constants::spec;
use crate::synth::matrix::offered::{DestinationOffer, SourceOffer};
use crate::synth::matrix::{Destination, Source};
use crate::{declared, MatrixOffers, Part};

/// Detune's end either way, in hundredths of a half step, and where it starts; and the hundredths in a half step.
const MOST_DETUNE: i64 = 400;
const HUNDREDTHS: f64 = 100.0;
const STARTING_DETUNE: i64 = 10;
/// Where the levels, Uneven and Drift start, in percent.
const STARTING_LEVEL: i64 = 70;
const STARTING_UNEVEN: i64 = 30;
const STARTING_DRIFT: i64 = 15;

pub(crate) static OSC1_WAVE: Setting<ChoiceKind<GrowlWave>> = Setting::new(
    constants::OSC1_WAVE,
    text::MSG_OSC1_WAVE,
    ChoiceKind::named(text::MSG_WAVE_NAMES),
)
.defaulting_to(GrowlWave::Saw);
pub(crate) static OSC1_OCTAVE: Setting<ListedNumberKind> =
    declared::steps(constants::OSC1_OCTAVE, text::MSG_OSC1_OCTAVE, &FOOTAGES, shown::footage)
        .defaulting_to(NOTE_FOOTAGE);
pub(crate) static OSC2_WAVE: Setting<ChoiceKind<GrowlWave>> = Setting::new(
    constants::OSC2_WAVE,
    text::MSG_OSC2_WAVE,
    ChoiceKind::named(text::MSG_WAVE_NAMES),
)
.defaulting_to(GrowlWave::Saw);
pub(crate) static OSC2_OCTAVE: Setting<ListedNumberKind> =
    declared::steps(constants::OSC2_OCTAVE, text::MSG_OSC2_OCTAVE, &FOOTAGES, shown::footage)
        .defaulting_to(NOTE_FOOTAGE);
pub(crate) static DETUNE: Setting<WholeKind> =
    declared::hundredths(constants::DETUNE, text::MSG_DETUNE, MOST_DETUNE, text::MSG_DETUNE_SHOWN)
        .defaulting_to(STARTING_DETUNE);
pub(crate) static FM: Setting<WholeKind> = declared::percent(constants::FM, text::MSG_FM, 0);
pub(crate) static DUO: Setting<FlagKind> = Setting::new(constants::DUO, text::MSG_DUO, FlagKind);
pub(crate) static LEVEL1: Setting<WholeKind> =
    declared::percent(constants::LEVEL1, text::MSG_LEVEL1, STARTING_LEVEL);
pub(crate) static LEVEL2: Setting<WholeKind> =
    declared::percent(constants::LEVEL2, text::MSG_LEVEL2, STARTING_LEVEL);
pub(crate) static NOISE: Setting<WholeKind> =
    declared::percent(constants::NOISE, text::MSG_NOISE, 0);
pub(crate) static UNEVEN: Setting<WholeKind> =
    declared::percent(constants::UNEVEN, text::MSG_UNEVEN, STARTING_UNEVEN);
pub(crate) static DRIFT: Setting<WholeKind> =
    declared::percent(constants::DRIFT, text::MSG_DRIFT, STARTING_DRIFT);

/// What each gauge the Mod Matrix moves is called and where in `OscillatorModulation::of_type` its move lands.
const fn offer(name: &'static str, label: &'static str, index: usize) -> DestinationOffer {
    DestinationOffer::new(name, label, Destination::OfType(index))
}

pub static GROWL: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_GROWL_NAME,
    offers: MatrixOffers {
        sources: &[SourceOffer::new(spec::OSC1, shared::MSG_OSC1_OFFER, Source::Osc(0))],
        destinations: &[
            offers::OSC1_PITCH,
            offers::OSC1_DETUNE,
            offers::OSC1_FINE,
            offers::OSC2_PITCH,
            // The Detune gauge tunes the same oscillator and stands in the pickers for both.
            offers::OSC2_DETUNE.unlisted(),
            offers::OSC2_FINE,
            offer(constants::DETUNE, shared::MSG_OSC2_DETUNE_OFFER, type_move::GROWL_DETUNE),
            offer(constants::FM, text::MSG_FM_OFFER, type_move::GROWL_FM),
            offer(constants::LEVEL1, shared::MSG_OSC1_LEVEL_OFFER, type_move::GROWL_LEVEL1),
            // Basic's Osc 1 / Level, which the Level 1 gauge stands in the pickers for.
            offer(spec::OSC1_LEVEL, shared::MSG_OSC1_LEVEL_OFFER, type_move::GROWL_LEVEL1)
                .unlisted(),
            offer(constants::LEVEL2, text::MSG_LEVEL2_OFFER, type_move::GROWL_LEVEL2),
            offer(constants::NOISE, text::MSG_NOISE_OFFER, type_move::GROWL_NOISE),
            offer(constants::UNEVEN, text::MSG_UNEVEN_OFFER, type_move::GROWL_UNEVEN),
            offer(constants::DRIFT, text::MSG_DRIFT_OFFER, type_move::GROWL_DRIFT),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: GROWL.name,
    part: &GROWL,
    build: built::<settings::GrowlOscillators>,
    tuning: tuned::<settings::GrowlOscillators>,
    editor: SavedObjectAccess::of::<settings::GrowlOscillators>(),
    plays: Polyphony::OneVoice,
    count: OscillatorCount::Several,
    range: Suitability::Any,
    suggested_range: Some(0..=119),
    aliasing: Aliasing::Avoided,
    // Its tracking, sharp at the bottom and flat at the top, is the instrument's own sound (3648 A, 8008).
    tracking: Tracking::OwnSound,
    glide: GlideSupport::Offered,
    part_config: Some(&super::ONE_VOICE),
    presets: presets::PRESETS,
    gain_decibels: -0.7,
};
