// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ultrasawrus: up to 64 stacked saws in stereo, with more an octave up and down, a sub, saturation and a chorus.

mod presets;
pub(crate) mod settings;
mod sound;
mod stack;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;

use self::settings::{ChorusAmount, Width};
pub(crate) use self::sound::*;
use super::pictures::note;
use super::{
    built, no_techniques, offers, text as shared, tuned, type_move, Aliasing, GlideSupport,
    OscillatorCount, OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::settings::MAX_VOICES;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, PartConfig};

/// How far the saws are detuned from one another where they start, in percent.
const STARTING_SPREAD: i64 = 50;

/// How many saws the main stack may have, the fewest first, and how many it starts with.
pub const SAW_COUNTS: [i64; 5] = [7, 9, 16, 32, 64];
const STARTING_SAWS: i64 = 64;

pub(crate) static SAWS: Setting<ListedNumberKind> =
    declared::steps(spec::SAWS, text::MSG_SAWS, &SAW_COUNTS, shown::count)
        .defaulting_to(STARTING_SAWS);
pub(crate) static SPREAD: Setting<WholeKind> =
    declared::percent(spec::SPREAD, synth_text::MSG_SPREAD, STARTING_SPREAD);
pub(crate) static WIDTH: Setting<ChoiceKind<Width>> =
    Setting::new(spec::STEREO_WIDTH, text::MSG_WIDTH, ChoiceKind::named(text::MSG_WIDTH_NAMES))
        .defaulting_to(Width::Wide);
pub(crate) static LOW_CUT: Setting<FlagKind> =
    Setting::new(spec::LOW_CUT, text::MSG_LOW_CUT, FlagKind);
pub(crate) static OCTAVE_UP: Setting<WholeKind> =
    declared::percent(spec::OCTAVE_UP, text::MSG_OCTAVE_UP, 0);
pub(crate) static OCTAVE_DOWN: Setting<WholeKind> =
    declared::percent(spec::OCTAVE_DOWN, text::MSG_OCTAVE_DOWN, 0);
pub(crate) static SUB: Setting<WholeKind> = declared::percent(spec::SUB, text::MSG_SUB, 0);
pub(crate) static DRIVE: Setting<WholeKind> =
    declared::percent(spec::DRIVE, synth_text::MSG_DRIVE, 0);
pub(crate) static CHORUS: Setting<ChoiceKind<ChorusAmount>> =
    Setting::new(spec::CHORUS, text::MSG_CHORUS, ChoiceKind::named(text::MSG_CHORUS_NAMES))
        .defaulting_to(ChorusAmount::Off);

/// What Ultrasawrus starts on over its family's part config: eight voices.
static PART_CONFIG: PartConfig = PartConfig::Map(&[(spec::VOICES, PartConfig::Whole(8))]);

pub(crate) static ULTRASAWRUS: Part = Part {
    name: spec::ULTRASAWRUS,
    shown_name: text::MSG_ULTRASAWRUS_NAME,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            offers::SPREAD,
            DestinationOffer::new(
                spec::OCTAVE_UP,
                text::MSG_OCTAVE_UP_OFFER,
                Destination::OfType(type_move::OCTAVE_UP),
            ),
            DestinationOffer::new(
                spec::OCTAVE_DOWN,
                text::MSG_OCTAVE_DOWN_OFFER,
                Destination::OfType(type_move::OCTAVE_DOWN),
            ),
            DestinationOffer::new(
                spec::SUB,
                shared::MSG_SUB_OFFER,
                Destination::OfType(type_move::SUB),
            ),
            DestinationOffer::new(
                spec::DRIVE,
                text::MSG_DRIVE_OFFER,
                Destination::OfType(type_move::DRIVE),
            ),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: ULTRASAWRUS.name,
    part: &ULTRASAWRUS,
    build: built::<settings::UltrasawrusOscillators>,
    tuning: tuned::<settings::UltrasawrusOscillators>,
    editor: SavedObjectAccess::of::<settings::UltrasawrusOscillators>(),
    plays: Polyphony::Voices(MAX_VOICES),
    count: OscillatorCount::Several,
    range: Suitability::Chords,
    suggested_range: |_| Some(31..=126),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Offered,
    part_config: Some(&PART_CONFIG),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[note(MovedBy::EveryBut(const { &[CHORUS.id()] }))]),
    gain_decibels: -1.7,
    techniques: no_techniques,
};
