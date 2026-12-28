// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar: a clean electric guitar or an electric bass by modal synthesis, each string a voice of its own, played
//! by a plectrum, fingers, tapping, a slapping thumb or a muted thumb, heard through its pickups and their circuit, a
//! bass fretted or fretless. A note is played at the string and fret it is placed at before it is played: the place a
//! style brings, else where the Guitar's fretting hand places it. A new instrument made with it starts with no filter
//! and its Amp unhooked, since its strings decay by themselves.

mod bass;
mod board;
pub mod chord_shapes;
pub mod constants;
mod electric;
pub mod fingering;
mod hand_shape;
mod level;
mod modal;
mod noises;
mod presets;
mod resting_hand;
pub(crate) mod settings;
mod sound;
mod strings;
pub mod strokes;
pub(crate) mod text;
mod touches;

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject as _, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::synths;

use self::electric::{PickupSelection, PickupType};
use self::fingering::OpenTuning;
use self::settings::{GuitarMode, PlayedWith, RingLength};
pub(crate) use self::sound::{GuitarSound, GuitarVoice};
use self::strings::{GuitarBody, StringSet};
use self::strokes::JoiningKey;
pub use self::text::MSG_TUNING_NAMES;
pub use self::touches::{squeal_semitones, GuitarTechnique, TechniqueSlots, BEND, PALM_MUTE};
use super::pictures::note;
use super::{
    built, tuned, type_move, Aliasing, GlideSupport, LaneLayout, OscillatorCount, OscillatorEntry,
    Polyphony, Suitability, Tracking,
};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::note_details::{NoteStyle, NoteToPlace, StrumPlace};
use crate::synth::sound::settings::DISCONNECT_AMP;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, PartConfig};

/// Where the pick strikes, in millimeters from the bridge: its nearest, its farthest and where it starts.
const NEAREST_PICK: i64 = 20;
const FARTHEST_PICK: i64 = 200;
const STARTING_PICK: i64 = 90;
/// Where Hardness, Pick noise, Finger noise, Palm mute depth and Tone start, in percent.
const STARTING_HARDNESS: i64 = 70;
const STARTING_PICK_NOISE: i64 = 50;
const STARTING_FINGER_NOISE: i64 = 20;
const STARTING_PALM_MUTE_DEPTH: i64 = 60;
const STARTING_TONE: i64 = 100;
/// The Bend technique's most rise and where it starts, in cents: a step and a half, and a whole step (4483 A).
const MOST_BEND_CENTS: i64 = 300;
const STARTING_BEND_CENTS: i64 = 200;
/// The Bend technique's shortest and longest rise, and where it starts, in milliseconds.
const SHORTEST_BEND: i64 = 50;
const LONGEST_BEND: i64 = 500;
const STARTING_BEND: i64 = 150;
/// A guitar's shortest Ring time and where it starts, a bass's, and the longest of both, in milliseconds: the shortest is
/// as long as the lowest string is heard under a hand that comes down on it at once.
const SHORTEST_RING: i64 = 150;
const STARTING_RING: i64 = 1440;
const SHORTEST_BASS_RING: i64 = 500;
const STARTING_BASS_RING: i64 = 750;
const LONGEST_RING: i64 = 5000;
/// The highest fret the fretting hand's first finger is at.
const HIGHEST_POSITION: i64 = 12;

pub(crate) static MODE: Setting<ChoiceKind<GuitarMode>> =
    Setting::new(spec::MODE, synth_text::MSG_MODE, ChoiceKind::named(text::MSG_MODE_NAMES))
        .defaulting_to(GuitarMode::Electric);
pub(crate) static PLAYED_WITH: Setting<ChoiceKind<PlayedWith, NamedWords>> = Setting::new(
    constants::PLAYED_WITH,
    text::MSG_PLAYED_WITH,
    ChoiceKind::only_named(text::MSG_PLAYED_WITH_NAMES),
)
.defaulting_to(PlayedWith::Plectrum);
pub(crate) static BASS_PLAYED_WITH: Setting<ChoiceKind<PlayedWith, NamedWords>> = Setting::new(
    constants::BASS_PLAYED_WITH,
    text::MSG_PLAYED_WITH,
    ChoiceKind::only_named(text::MSG_BASS_PLAYED_WITH_NAMES),
)
.defaulting_to(PlayedWith::Fingers);
pub(crate) static BASS_STRINGS: Setting<ChoiceKind<StringSet, NamedWords>> = Setting::new(
    constants::BASS_STRINGS,
    text::MSG_STRING_SET,
    ChoiceKind::only_named(text::MSG_BASS_STRINGS_NAMES),
)
.defaulting_to(StringSet::RoundWound);
pub(crate) static BASS_TUNING: Setting<ChoiceKind<OpenTuning, NamedWords>> = Setting::new(
    constants::BASS_TUNING,
    text::MSG_TUNING,
    ChoiceKind::only_named(text::MSG_BASS_TUNING_NAMES),
)
.defaulting_to(OpenTuning::FourString);
/// Whether the bass has no frets, its fingertips stopping the strings on the fingerboard.
pub(crate) static FRETLESS: Setting<FlagKind> =
    Setting::new(constants::FRETLESS, text::MSG_FRETLESS, FlagKind).defaulting_to(false);
/// How much a fretless string touches the fingerboard in front of the fingertip: none is the fingertip alone.
pub(crate) static MWAH: Setting<WholeKind> =
    declared::percent(constants::MWAH, text::MSG_MWAH, board::GENTLE_MWAH);
pub(crate) static PICK_POSITION: Setting<WholeKind> = declared::bounded(
    constants::PICK_POSITION,
    text::MSG_PICK_POSITION,
    (NEAREST_PICK, FARTHEST_PICK),
    synths::MSG_MILLIMETERS_SHOWN,
)
.defaulting_to(STARTING_PICK);
pub(crate) static HARDNESS: Setting<WholeKind> =
    declared::percent(constants::HARDNESS, text::MSG_HARDNESS, STARTING_HARDNESS);
/// Whether the hand plays notes that start together one after another, as it reaches their strings.
pub(crate) static STRUM_CHORDS: Setting<FlagKind> =
    Setting::new(constants::STRUM_CHORDS, text::MSG_STRUM_CHORDS, FlagKind).defaulting_to(true);
pub(crate) static PICK_NOISE: Setting<WholeKind> =
    declared::percent(constants::PICK_NOISE, text::MSG_PICK_NOISE, STARTING_PICK_NOISE);
pub(crate) static FINGER_NOISE: Setting<WholeKind> =
    declared::percent(constants::FINGER_NOISE, text::MSG_FINGER_NOISE, STARTING_FINGER_NOISE);
pub(crate) static STRINGS: Setting<ChoiceKind<StringSet, NamedWords>> = Setting::new(
    constants::STRINGS,
    text::MSG_STRINGS,
    ChoiceKind::only_named(text::MSG_STRINGS_NAMES),
)
.defaulting_to(StringSet::Regular);
pub(crate) static PALM_MUTE_DEPTH: Setting<WholeKind> = declared::percent(
    constants::PALM_MUTE_DEPTH,
    text::MSG_PALM_MUTE_DEPTH,
    STARTING_PALM_MUTE_DEPTH,
);
/// How long a string rings once its note has ended.
pub(crate) static STRINGS_RING: Setting<ChoiceKind<RingLength, NamedWords>> = Setting::new(
    constants::STRINGS_RING,
    text::MSG_STRINGS_RING,
    ChoiceKind::only_named(text::MSG_STRINGS_RING_NAMES),
)
.defaulting_to(RingLength::NextNote);
/// How long a guitar's lowest string is heard once no note is down, the hand coming to rest on it, where the strings
/// ring until the next note.
pub(crate) static RING_TIME: Setting<WholeKind> = declared::milliseconds(
    constants::RING_TIME,
    text::MSG_RING_TIME,
    (SHORTEST_RING, LONGEST_RING),
)
.defaulting_to(STARTING_RING);
/// How long a bass's lowest string is heard once no note is down, the hand coming to rest on it, where the strings ring
/// until the next note.
pub(crate) static BASS_RING_TIME: Setting<WholeKind> = declared::milliseconds(
    constants::BASS_RING_TIME,
    text::MSG_RING_TIME,
    (SHORTEST_BASS_RING, LONGEST_RING),
)
.defaulting_to(STARTING_BASS_RING);
/// Whether every note is palm-muted, at Palm mute depth, with no keyswitch.
pub(crate) static ALWAYS_PALM_MUTE: Setting<FlagKind> =
    Setting::new(constants::ALWAYS_PALM_MUTE, text::MSG_ALWAYS_PALM_MUTE, FlagKind)
        .defaulting_to(false);
/// How far the Bend technique raises a note, in cents: a half step is 100, a whole step 200, a step and a half 300.
pub(crate) static BEND_AMOUNT: Setting<WholeKind> = declared::bounded(
    constants::BEND_AMOUNT,
    text::MSG_BEND_AMOUNT,
    (0, MOST_BEND_CENTS),
    synths::MSG_CENTS_SHOWN,
)
.defaulting_to(STARTING_BEND_CENTS);
pub(crate) static BEND_TIME: Setting<WholeKind> = declared::milliseconds(
    constants::BEND_TIME,
    text::MSG_BEND_TIME,
    (SHORTEST_BEND, LONGEST_BEND),
)
.defaulting_to(STARTING_BEND);
pub(crate) static PICKUPS: Setting<ChoiceKind<PickupSelection>> =
    Setting::new(constants::PICKUPS, text::MSG_PICKUPS, ChoiceKind::named(text::MSG_PICKUPS_NAMES))
        .defaulting_to(PickupSelection::Neck);
pub(crate) static PICKUP_TYPE: Setting<ChoiceKind<PickupType>> = Setting::new(
    constants::PICKUP_TYPE,
    text::MSG_PICKUP_TYPE,
    ChoiceKind::named(text::MSG_PICKUP_TYPE_NAMES),
)
.defaulting_to(PickupType::SingleCoil);
pub(crate) static TONE: Setting<WholeKind> =
    declared::percent(constants::TONE, text::MSG_TONE, STARTING_TONE);
pub(crate) static BODY: Setting<ChoiceKind<GuitarBody>> =
    Setting::new(constants::BODY, text::MSG_BODY, ChoiceKind::named(text::MSG_BODY_NAMES))
        .defaulting_to(GuitarBody::Solid);
pub(crate) static TUNING: Setting<ChoiceKind<OpenTuning, NamedWords>> =
    Setting::new(constants::TUNING, text::MSG_TUNING, ChoiceKind::only_named(MSG_TUNING_NAMES))
        .defaulting_to(OpenTuning::Standard);
pub(crate) static POSITION: Setting<WholeKind> =
    Setting::new(constants::POSITION, text::MSG_POSITION, WholeKind::between(0, HIGHEST_POSITION))
        .defaulting_to(0);

/// A new Guitar has no filter after its strings and its Amp unhooked, its strings decaying by themselves.
static PART_CONFIG: PartConfig = PartConfig::Map(&[(
    SoundWords::FILTER,
    PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))]),
)]);

pub(crate) static GUITAR: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_GUITAR_NAME,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            DestinationOffer::new(
                spec::BEND_AMOUNT,
                text::MSG_BEND_AMOUNT_OFFER,
                Destination::OfType(type_move::BEND),
            ),
            DestinationOffer::new(
                spec::BEND_TIME,
                text::MSG_BEND_TIME_OFFER,
                Destination::OfType(type_move::BEND_TIME),
            ),
            DestinationOffer::new(
                constants::PICK_NOISE,
                text::MSG_PICK_NOISE_OFFER,
                Destination::OfType(type_move::PICK_NOISE),
            ),
            DestinationOffer::new(
                constants::FINGER_NOISE,
                text::MSG_FINGER_NOISE_OFFER,
                Destination::OfType(type_move::FINGER_NOISE),
            ),
        ],
    },
    unhooks: &[DISCONNECT_AMP.id()],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: GUITAR.name,
    part: &GUITAR,
    build: built::<settings::GuitarOscillators>,
    tuning: tuned::<settings::GuitarOscillators>,
    editor: SavedObjectAccess::of::<settings::GuitarOscillators>(),
    plays: Polyphony::Lanes(LaneLayout {
        count: fingering::MOST_STRINGS as i64,
        place: place_notes,
        lands_before,
        strum_key,
    }),
    count: OscillatorCount::Several,
    range: Suitability::Chords,
    suggested_range: suggested_range_of,
    register_octaves: |spec| settings::GuitarOscillators::from_data(spec).table().register_octaves,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&PART_CONFIG),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[note(MovedBy::EveryBut(
        const {
            &[
                STRINGS_RING.id(),
                RING_TIME.id(),
                BASS_RING_TIME.id(),
                STRUM_CHORDS.id(),
                PICK_NOISE.id(),
                BEND_AMOUNT.id(),
                BEND_TIME.id(),
            ]
        },
    ))]),
    gain_decibels: PIANO_LEVEL_DECIBELS,
    techniques: techniques_of,
};

/// The names of the techniques a Guitar's mode plays, in slot order, by its spec.
fn techniques_of(spec: &Data) -> Vec<&'static str> {
    let techniques = settings::GuitarOscillators::from_data(spec).table().techniques;
    techniques.iter().map(|technique| technique.label()).collect()
}

/// The notes a Guitar's spec is made for: those its mode's tuning reaches.
fn suggested_range_of(spec: &Data) -> Option<RangeInclusive<u8>> {
    let range = settings::GuitarOscillators::from_data(spec).tuning().range();
    Some(*range.start() as u8..=*range.end() as u8)
}

/// How far the Guitar's sound is turned, in decibels, to play as loud as the General MIDI piano.
const PIANO_LEVEL_DECIBELS: f64 = -2.3;

/// Every note of a list that has no place yet placed by the fretting hand a spec's Fingering column sets, and every one
/// that has no stroke yet given one by the hand that plays it, which strums the notes that start together.
fn place_notes(spec: &Data, notes: &mut [NoteToPlace]) {
    let guitar = settings::GuitarOscillators::from_data(spec);
    guitar.fretting_hand().place_notes(notes);
    guitar.hands().stroke_notes(notes);
}

/// When the hand that a spec plays with reaches the string of a key that joins a chord.
fn strum_key(spec: &Data, key: JoiningKey) -> StrumPlace {
    settings::GuitarOscillators::from_data(spec).hands().chord_spread().joining(key)
}

/// How long before a note of a style the hand that a spec plays with lands on its string, in seconds; none for a note
/// no hand rests before.
fn lands_before(spec: &Data, style: &NoteStyle) -> f64 {
    let rest = settings::GuitarOscillators::from_data(spec).hands().rest_of(style);
    rest.map_or(0.0, |rest| rest.seconds)
}
