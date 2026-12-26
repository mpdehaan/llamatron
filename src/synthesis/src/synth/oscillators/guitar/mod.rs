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
mod modal;
mod presets;
pub(crate) mod settings;
mod sound;
mod strings;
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
use self::settings::{BendAmount, GuitarMode, PlayedWith};
pub(crate) use self::sound::{GuitarSound, GuitarVoice};
use self::strings::{GuitarBody, StringSet};
pub use self::text::MSG_TUNING_NAMES;
pub use self::touches::{BEND, PALM_MUTE};
use super::pictures::note;
use super::{
    built, tuned, Aliasing, GlideSupport, LaneLayout, OscillatorCount, OscillatorEntry, Polyphony,
    Suitability, Tracking,
};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::note_details::NoteToPlace;
use crate::synth::sound::settings::DISCONNECT_AMP;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, PartConfig};

/// Where the pick strikes, in millimeters from the bridge: its nearest, its farthest and where it starts.
const NEAREST_PICK: i64 = 20;
const FARTHEST_PICK: i64 = 200;
const STARTING_PICK: i64 = 90;
/// Where Hardness, Palm mute depth and Tone start, in percent.
const STARTING_HARDNESS: i64 = 70;
const STARTING_PALM_MUTE_DEPTH: i64 = 60;
const STARTING_TONE: i64 = 100;
/// The Bend technique's shortest and longest rise, and where it starts, in milliseconds.
const SHORTEST_BEND: i64 = 50;
const LONGEST_BEND: i64 = 500;
const STARTING_BEND: i64 = 150;
/// The highest fret the fretting hand's first finger is at.
const HIGHEST_POSITION: i64 = 12;
/// The guitar's lowest and highest notes in standard tuning, which a new Guitar starts with.
const STANDARD_RANGE: RangeInclusive<i64> = OpenTuning::Standard.range();
const LOWEST_NOTE: u8 = *STANDARD_RANGE.start() as u8;
const HIGHEST_NOTE: u8 = *STANDARD_RANGE.end() as u8;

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
/// Whether a note's string rings on past the note's end, until the string is played again.
pub(crate) static LET_RING: Setting<FlagKind> =
    Setting::new(constants::LET_RING, text::MSG_LET_RING, FlagKind).defaulting_to(false);
/// Whether every note is palm-muted, at Palm mute depth, with no keyswitch.
pub(crate) static ALWAYS_PALM_MUTE: Setting<FlagKind> =
    Setting::new(constants::ALWAYS_PALM_MUTE, text::MSG_ALWAYS_PALM_MUTE, FlagKind)
        .defaulting_to(false);
pub(crate) static BEND_AMOUNT: Setting<ChoiceKind<BendAmount>> = Setting::new(
    constants::BEND_AMOUNT,
    text::MSG_BEND_AMOUNT,
    ChoiceKind::named(text::MSG_BEND_AMOUNT_NAMES),
)
.defaulting_to(BendAmount::WholeStep);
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
    offers: MatrixOffers::NOTHING,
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
    }),
    count: OscillatorCount::Several,
    range: Suitability::Chords,
    suggested_range: Some(LOWEST_NOTE..=HIGHEST_NOTE),
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&PART_CONFIG),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[note(MovedBy::EveryBut(
        const { &[LET_RING.id(), BEND_AMOUNT.id(), BEND_TIME.id()] },
    ))]),
    gain_decibels: PIANO_LEVEL_DECIBELS,
    techniques: techniques_of,
};

/// The names of the techniques a Guitar's mode plays, in slot order, by its spec.
fn techniques_of(spec: &Data) -> Vec<&'static str> {
    let techniques = settings::GuitarOscillators::from_data(spec).table().techniques;
    techniques.iter().map(|technique| technique.label()).collect()
}

/// How far the Guitar's sound is turned, in decibels, to play as loud as the General MIDI piano.
const PIANO_LEVEL_DECIBELS: f64 = -3.1;

/// Every note of a list that has no place yet placed by the fretting hand a spec's Fingering column sets.
fn place_notes(spec: &Data, notes: &mut [NoteToPlace]) {
    settings::GuitarOscillators::from_data(spec).fretting_hand().place_notes(notes);
}
