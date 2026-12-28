// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Stringy: the 1970s divide-down string ensemble. Every key plays from one shared tone source, a master clock divided
//! into the top octave and halved down, each key gated through a contour of its own, its sections' staircase saws and
//! squares through fixed formants. A new instrument made with it starts with the Chorus in Ensemble 1.

pub mod constants;
mod pictures;
mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::sound::*;
use super::pictures::note;
use super::{
    built, no_techniques, text as shared, tuned, Aliasing, GlideSupport, OscillatorCount,
    OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::effects::chorus;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::sound::settings::DISCONNECT_AMP;
use crate::{declared, MatrixOffers, Part, PartConfig, Unit};

/// Where the sections start, in percent: the violins full, the violas and cellos under them, the rest silent.
const STARTING_VIOLIN: i64 = 80;
const STARTING_VIOLA: i64 = 60;
const STARTING_CELLO: i64 = 40;
/// The contour's longest Crescendo and Sustain, and where they start, in milliseconds.
const LONGEST_CRESCENDO: i64 = 3000;
const STARTING_CRESCENDO: i64 = 150;
const LONGEST_SUSTAIN: i64 = 5000;
const STARTING_SUSTAIN: i64 = 800;
const SHORTEST_CONTOUR: i64 = 1;
/// How far apart the two masters may be and where they start, in tenths of a cent.
const MOST_DETUNE: i64 = 150;
const STARTING_DETUNE: i64 = 30;
/// Where Brightness and Age start, in percent.
const STARTING_BRIGHTNESS: i64 = 50;
const STARTING_AGE: i64 = 25;

pub(crate) static VIOLIN: Setting<WholeKind> =
    declared::percent(constants::VIOLIN, text::MSG_VIOLIN, STARTING_VIOLIN);
pub(crate) static VIOLA: Setting<WholeKind> =
    declared::percent(constants::VIOLA, text::MSG_VIOLA, STARTING_VIOLA);
pub(crate) static CELLO: Setting<WholeKind> =
    declared::percent(constants::CELLO, text::MSG_CELLO, STARTING_CELLO);
pub(crate) static BASS: Setting<WholeKind> = declared::percent(constants::BASS, text::MSG_BASS, 0);
pub(crate) static HORN: Setting<WholeKind> = declared::percent(constants::HORN, text::MSG_HORN, 0);
pub(crate) static TRUMPET: Setting<WholeKind> =
    declared::percent(constants::TRUMPET, text::MSG_TRUMPET, 0);
pub(crate) static CRESCENDO: Setting<WholeKind> = declared::milliseconds(
    constants::CRESCENDO,
    text::MSG_CRESCENDO,
    (SHORTEST_CONTOUR, LONGEST_CRESCENDO),
)
.defaulting_to(STARTING_CRESCENDO);
pub(crate) static SUSTAIN: Setting<WholeKind> = declared::milliseconds(
    constants::SUSTAIN,
    text::MSG_SUSTAIN,
    (SHORTEST_CONTOUR, LONGEST_SUSTAIN),
)
.defaulting_to(STARTING_SUSTAIN);
pub(crate) static BRIGHTNESS: Setting<WholeKind> =
    declared::percent(constants::BRIGHTNESS, text::MSG_BRIGHTNESS, STARTING_BRIGHTNESS);
pub(crate) static DETUNE: Setting<WholeKind> =
    declared::gauge(constants::DETUNE, shared::MSG_DETUNE, (0, MOST_DETUNE), Unit::TenthCents)
        .defaulting_to(STARTING_DETUNE);
pub(crate) static AGE: Setting<WholeKind> =
    declared::percent(constants::AGE, text::MSG_AGE, STARTING_AGE);

/// A new Stringy has its notes opened by their own contours, no filter after its formants, and the Chorus in String
/// Ensemble, which is the string machine's sound.
static PART_CONFIG: PartConfig = PartConfig::Map(&[
    (SoundWords::FILTER, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))])),
    (
        spec::EFFECTS,
        PartConfig::List(&[PartConfig::Map(&[(
            spec::EFFECT,
            PartConfig::Text(chorus::constants::NAME),
        )])]),
    ),
]);

pub(crate) static STRINGY: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_STRINGY_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[DISCONNECT_AMP.id()],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: STRINGY.name,
    part: &STRINGY,
    build: built::<settings::StringyOscillators>,
    tuning: tuned::<settings::StringyOscillators>,
    editor: SavedObjectAccess::of::<settings::StringyOscillators>(),
    plays: Polyphony::Keys,
    count: OscillatorCount::Several,
    range: Suitability::Chords,
    suggested_range: |_| Some(0..=115),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&PART_CONFIG),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[
        note(MovedBy::EveryBut(const { &[CRESCENDO.id(), SUSTAIN.id()] })),
        pictures::SWELL,
    ]),
    gain_decibels: -1.2,
    techniques: no_techniques,
};
