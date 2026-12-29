// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Slow blues, as rough presets read from the retired blues template's row: twelve-bar choruses, a piano striking the
//! chords on every eighth, a lead guitar answering and taking the solos, the bass walking slowly, the drums moving to
//! the ride with a rim click, at 54 to 70 beats a minute, in major keys. The research note (genres/BLUES.md) gives
//! twelve-eight time, room for long answers and the drums on the ride with soft ghost notes. The band and the drums
//! play on triplets, the template's eighths placed long and short; the riding cymbal plays three to a beat. Every
//! state and share is judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{BLUES, SLOW_BLUES};
use llamatron_music_theory::numeral::KeyScale;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
};

use crate::band::{MemberStyle, MemberType, PlayerRole};
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, Strength};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::entries::EntryOrder;
use crate::genres::blues::{
    APPROACH, BRIDGE, PRE_CHORUS, SLOW_CHANGE, SLOW_FORMS, SONG_TYPES, SUNG_LINES, TWELVE_BAR,
};
use crate::genres::keys::GUITAR_KEYS;
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits, TypePresets};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, keyboard, kick, percussion, scale, second_lines,
    snare, solos, tune, Trait,
};

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const PIANO: i64 = 1;
const LEAD_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const PIANO_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

static CHORUSES: [Weighted<ChordLoop>; 2] = [share(SLOW_CHANGE, 65.0), share(TWELVE_BAR, 35.0)];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&CHORUSES),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&CHORUSES),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: APPROACH,
    },
    100.0,
)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::GradualBuild, 55.0), share(EnergyCurve::SteppedRise, 45.0)];

/// The drummer: the template's slow and sparse bar, then its slow twelve-eight with the hats three to a beat on the
/// triplets (WIZ-26.18), then the ride three to a beat with a rim click and ghost notes, then the ride with the snare
/// struck.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::ONE_AND_THREE,
        &kick::SOFT_PUSH_TO_ONE,
        &kick::SOFT_PUSH_TO_THREE,
        &kick::SOFT_PUSHES_TO_THREE_AND_ONE,
    ],
    snare: [
        &snare::BACKBEAT_EVEN,
        &snare::BACKBEAT,
        &snare::SIDE_STICK_WITH_GHOSTS,
        &snare::BACKBEAT_WITH_GHOSTS,
    ],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT_WITH_A_PICKUP,
        &cymbals::HATS_IN_TRIPLETS,
        &cymbals::RIDE_IN_TRIPLETS,
        &cymbals::RIDE_IN_TRIPLETS_LOUD,
    ],
    percussion: [&percussion::NO_PERCUSSION; 4],
    enters: [1, 2, 5, 8],
    gives_way: GivingWay::None,
    feel: &drum_feel::LAID_BACK,
    fills: &fills::DOWN_THE_KIT,
};

static PLAYERS: [MemberStyle; 3] = [
    // The piano: a chord held while light, then quarter-note chords over the low root on one and three (catalog
    // 12), then the chords in eighths as written.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: PIANO_OCTAVE,
        part: [
            &keyboard::TRIAD_HELD,
            &keyboard::QUARTER_NOTE_CHORDS,
            &keyboard::TRIAD_EIGHTHS,
            &keyboard::HIGH_TRIAD_EIGHTHS,
        ],
        guitar: None,
        enters: [1, 3, 4, 8],
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        part: [
            &second_lines::OUT,
            &second_lines::ANSWER_AT_THE_END,
            &second_lines::ANSWER_FALLING,
            &second_lines::ANSWER_RISING,
        ],
        guitar: None,
        enters: [1, 3, 6, 9],
    },
    // The bass: the slow walk as written, then a walking line into each next root at the fullest.
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        part: [
            &bass::ROOT_HELD,
            &bass::ROOT_AND_FIFTH_HALVES,
            &bass::SLOW_WALK,
            &bass::WALKING_TO_EACH_CHORD,
        ],
        guitar: None,
        enters: [1, 3, 5, 7],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 19] = [
    &snare::GHOST_NOTES,
    &cymbals::SWING_RIDE,
    &fills::FILLS_IN_TRIPLETS,
    &drum_feel::SNARE_BEHIND_THE_BEAT,
    &bass::LEAD_IN_NOTES,
    &bass::TWELVE_EIGHT_BASS,
    &keyboard::TWELVE_TRIPLET_CHORDS,
    &tune::TWELVE_BAR_CALL,
    &tune::TRIPLET_TUNE_WITH_TURNS,
    &tune::SHORT_PHRASES_WITH_ROOM,
    &second_lines::LEAD_ANSWERS,
    &solos::PHRASE_AND_SPACE,
    &solos::SOLO_OF_FEW_LONG_NOTES,
    &solos::BENT_NOTES,
    &scale::BLUE_NOTES,
    &scale::CRUSHED_THIRD,
    &chords::SEVENTH_CHORDS,
    &chords::NINTH_CHORDS,
    &feel::TWELVE_EIGHT,
];

/// The orders the players come in by, with shares (judgment, from the arranging notes).
static ENTRY_ORDERS: [Weighted<EntryOrder>; 2] =
    [share(EntryOrder::BassDrumsChords, 60.0), share(EntryOrder::ChordsBassDrums, 40.0)];

pub(crate) static SLOW_BLUES_PRESETS: Subgenre = Subgenre {
    genre: BLUES,
    name: SLOW_BLUES,
    tempo: TempoLimits { slowest: 54, fastest: 70 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    by_type: TypePresets {
        chorus: None,
        pre_chorus_share: None,
        refrain_structures: None,
        twelve_bar_forms: Some(WeightedChoices::new(&SUNG_LINES)),
    },
    melody_method: MelodyMethod::PhraseBased,
    contrast: ContrastStrengths {
        register: Strength::None,
        note_density: Strength::None,
        sustained_notes: Strength::None,
        instrumentation: Strength::Low,
    },
    grid: RhythmGrid::Triplets,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Blues,
    riff: None,
    forms: WeightedChoices::new(&SLOW_FORMS),
    energy: SectionEnergy {
        intro: 3,
        verse: 3,
        pre_chorus: 4,
        chorus: 3,
        bridge: 4,
        solo: 5,
        ending: 7,
        peak: 9,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    entry_orders: WeightedChoices::new(&ENTRY_ORDERS),
    first_entries: &[],
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: TUNE_GUITAR,
};
