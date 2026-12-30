// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! SID: the home computer chip's voice, its four waves, ring modulation and sync, and an arpeggio of its own.

mod converter;
pub(crate) mod noise;
mod pictures;
mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod synced;
pub(crate) mod text;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::{errors, marks, shown, synths};

pub(crate) use self::sound::*;
use super::pictures::sound_entry;
use super::{
    built, no_techniques, offers, tuned, Aliasing, GlideSupport, OscillatorCount, OscillatorEntry,
    Polyphony, SidWave, Suitability, Tracking,
};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::settings::MAX_VOICES;
use crate::{declared, MatrixOffers, Part};

/// The pulse's width it starts on, in percent of a cycle: a square; and the half steps its second oscillator starts
/// from the first: a fifth.
const STARTING_PULSE_WIDTH: i64 = 50;
const STARTING_INTERVAL: i64 = 7;
/// The most half steps the second oscillator or a step of the arpeggio moves from the note either way, and the most
/// steps an arpeggio holds.
const MOST_INTERVAL: i64 = 24;
pub const MOST_ARPEGGIO_STEPS: usize = 8;
/// The most frames a step of the arpeggio lasts, and the frames a second its Frame rate offers, first the chip's
/// player's, where it starts.
const MOST_FRAMES_A_STEP: i64 = 4;
const FRAME_RATES: [i64; 4] = [50, 60, 100, 200];

pub(crate) static WAVE: Setting<ChoiceKind<SidWave>> =
    Setting::new(spec::WAVE, text::MSG_WAVE, ChoiceKind::named(text::MSG_SID_WAVE_NAMES))
        .defaulting_to(SidWave::Pulse);
pub(crate) static PULSE_WIDTH: Setting<WholeKind> =
    declared::percent(spec::PULSE_WIDTH, text::MSG_PULSE_WIDTH, STARTING_PULSE_WIDTH);
pub(crate) static RING_ON: Setting<FlagKind> =
    Setting::new(spec::RING_ON, text::MSG_RING_ON, FlagKind);
pub(crate) static SYNC_ON: Setting<FlagKind> =
    Setting::new(spec::SYNC_ON, text::MSG_SYNC_ON, FlagKind);
pub(crate) static INTERVAL: Setting<WholeKind> = declared::bounded(
    spec::INTERVAL,
    text::MSG_INTERVAL,
    (-MOST_INTERVAL, MOST_INTERVAL),
    marks::MSG_SEMITONES_SHOWN,
)
.defaulting_to(STARTING_INTERVAL);
/// The half steps from the note the voice steps through, a step a frame; a blank step is silent for its frame.
pub static ARPEGGIO: Setting<OptionalListKind<WholeKind>> = Setting::optional(
    spec::ARPEGGIO,
    text::MSG_ARPEGGIO,
    OptionalListKind::counted(
        WholeKind::between(-MOST_INTERVAL, MOST_INTERVAL),
        (1, MOST_ARPEGGIO_STEPS),
    ),
)
.error_text(errors::ERR_BAD_VALUE)
.drawn(ControlKind::OwnEditor)
.short(synths::MSG_ARPEGGIO_LABEL);
/// The frames each step of the arpeggio lasts.
pub(crate) static ARPEGGIO_SPEED: Setting<WholeKind> = declared::bounded(
    spec::ARPEGGIO_SPEED,
    text::MSG_ARPEGGIO_SPEED,
    (1, MOST_FRAMES_A_STEP),
    synths::MSG_NUMBER_SHOWN,
)
.defaulting_to(1);
/// The frames a second the arpeggio counts.
pub(crate) static FRAME_RATE: Setting<ListedNumberKind> =
    declared::steps(spec::FRAME_RATE, text::MSG_FRAME_RATE, &FRAME_RATES, shown::hertz);

pub(crate) static SID: Part = Part {
    name: spec::SID,
    shown_name: text::MSG_SID_NAME,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            offers::PULSE_WIDTH,
            offers::ONE_OSCILLATOR_PULSE_WIDTH,
            DestinationOffer::new(spec::INTERVAL, text::MSG_INTERVAL_OFFER, Destination::Interval),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: SID.name,
    part: &SID,
    build: built::<settings::SidOscillators>,
    tuning: tuned::<settings::SidOscillators>,
    editor: SavedObjectAccess::of::<settings::SidOscillators>(),
    plays: Polyphony::Voices(MAX_VOICES),
    count: OscillatorCount::One,
    range: Suitability::Any,
    suggested_range: |_| Some(0..=120),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&super::ONE_VOICE),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[
        sound_entry(MovedBy::Every, pictures::wave_drawn),
        pictures::ARPEGGIO_STEPS,
    ]),
    gain_decibels: -5.5,
    techniques: no_techniques,
};
