// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rock ballad, as rough presets read from the retired rock template's row: a clean guitar picking the chord's
//! strings, an organ holding the chords once the song lifts, roots held on the bass, harmony voices in the big
//! choruses and a guitar solo, at 64 to 80 beats a minute, in major keys nine songs in ten. The research note
//! (genres/ROCK.md) gives keys or a clean guitar alone first and the band entering at a chorus; every state and share
//! is judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{ROCK, ROCK_BALLAD};
use llamatron_music_theory::numeral::{KeyScale, I, III, IV, V, VI, VII};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
    MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{GuitarMarks, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::BALLAD;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    second_lines, snare, solos, sound, together, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const CLEAN_GUITAR: i64 = 28;
const ORGAN: i64 = 19;
const LEAD_GUITAR: i64 = 31;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "one five six four", "six four one five", "one five four" and "four chord".
static MAJOR_VERSE: [Weighted<ChordLoop>; 4] = [
    share(&[I, IV, VI, V], 35.0),
    share(&[VI, IV, I, V], 20.0),
    share(&[I, V, IV, IV], 15.0),
    share(&[I, VI, IV, V], 30.0),
];

static MAJOR_PRE_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[IV, IV, V, V], 60.0), share(&[VI, IV, V, V], 40.0)];

static MAJOR_CHORUS: [Weighted<ChordLoop>; 3] =
    [share(&[I, V, VI, IV], 55.0), share(&[IV, I, V, V], 15.0), share(&[IV, V, I, VI], 30.0)];

static MAJOR_BRIDGE: [Weighted<ChordLoop>; 3] =
    [share(&[VI, IV, I, V], 50.0), share(&[IV, V, VI, VI], 20.0), share(&[IV, IV, V, V], 30.0)];

/// The retired template's "minor anthem".
static MINOR_VERSE: [Weighted<ChordLoop>; 1] = [share(&[I, VI, III, VII], 100.0)];

static MINOR_PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, VI, VII, VII], 100.0)];

static MINOR_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[VI, III, VII, I], 100.0)];

static MINOR_BRIDGE: [Weighted<ChordLoop>; 1] = [share(&[IV, VI, VII, VII], 100.0)];

static HARMONY: [Weighted<ScaleHarmony>; 2] = [
    share(
        ScaleHarmony {
            scale: KeyScale::Major,
            verse: WeightedChoices::new(&MAJOR_VERSE),
            pre_chorus: WeightedChoices::new(&MAJOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MAJOR_CHORUS),
            bridge: WeightedChoices::new(&MAJOR_BRIDGE),
            approach: V,
        },
        90.0,
    ),
    share(
        ScaleHarmony {
            scale: KeyScale::Minor,
            verse: WeightedChoices::new(&MINOR_VERSE),
            pre_chorus: WeightedChoices::new(&MINOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MINOR_CHORUS),
            bridge: WeightedChoices::new(&MINOR_BRIDGE),
            approach: VII,
        },
        10.0,
    ),
];

/// The retired template's forms, with its sixteen-bar solo.
static WITH_A_SOLO: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static PRE_CHORUS_AND_A_SOLO: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] =
    [share(&WITH_A_SOLO, 45.0), share(&WITH_A_BRIDGE, 30.0), share(&PRE_CHORUS_AND_A_SOLO, 25.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::GradualBuild, 55.0), share(EnergyCurve::SteppedRise, 45.0)];

/// The drummer: a side stick and the hats in quarters, then the snare and the hats in eighths, then the hats half
/// open, then the ride.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::SOFTLY_PUSHED_AFTER_THREE,
        &kick::PUSHED_AFTER_THREE,
        &kick::PUSHED_AFTER_THREE,
        &kick::PUSHED_AFTER_THREE,
    ],
    snare: [&snare::SIDE_STICK_EVEN, &snare::BACKBEAT, &snare::BACKBEAT, &snare::BACKBEAT],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT_SOFT,
        &cymbals::HATS_IN_EIGHTHS_EVEN,
        &cymbals::OPEN_HAT_IN_EIGHTHS,
        &cymbals::RIDE_IN_EIGHTHS,
    ],
    percussion: [&percussion::NO_PERCUSSION; 4],
    enters: [1, 4, 7, 9],
    gives_way: GivingWay::Some,
    feel: &drum_feel::LAID_BACK,
    fills: &fills::REST_FOR_A_BEAT,
};

static PLAYERS: [MemberStyle; 5] = [
    // The clean guitar: the strings picked a beat apart, then picked up and down the chord, then half-note
    // strums, then the template's strum.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: CLEAN_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: GUITAR_OCTAVE,
        part: [
            &guitar::PICKED_HALVES,
            &guitar::ARPEGGIO_UP_DOWN,
            &guitar::HALF_STRUMS,
            &guitar::FOLK_STRUM,
        ],
        guitar: Some(GuitarMarks {
            voicing: [&guitar::TRIAD_RINGING; 4],
            strum: &guitar::SPREAD_14_LOOSE_6,
        }),
        enters: [1, 4, 6, 9],
    },
    // The organ: a pad held while light, then quarter-note chords, then the rocking broken chord, then the
    // chord an octave up held (catalog 12, 119).
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ORGAN,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        part: [
            &keyboard::TRIAD_HELD,
            &keyboard::QUARTER_NOTE_CHORDS,
            &keyboard::ROCKING_BROKEN_CHORD,
            &keyboard::HIGH_TRIAD_HELD,
        ],
        guitar: None,
        enters: [5, 6, 8, 10],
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
            &second_lines::OUT,
            &second_lines::ANSWER_AT_THE_END,
            &second_lines::ANSWER_RISING,
        ],
        guitar: None,
        enters: [1, 3, 6, 9],
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        part: [&horns::OUT, &horns::OUT, &horns::TRIAD_HELD, &horns::HIGH_TRIAD_HELD],
        guitar: None,
        enters: [7, 7, 7, 9],
    },
    // The bass: root and fifth as written, then pumping eighths at the peak (catalog: 30 at the peak).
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
            &bass::ROOT_AND_FIFTH_SPACED,
            &bass::PUMPING_EIGHTHS,
        ],
        guitar: None,
        enters: [1, 5, 7, 10],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 13] = [
    &kick::BEATS_ONE_AND_THREE,
    &bass::LEAD_IN_NOTES,
    &bass::FALLING_BASS,
    &bass::BALLAD,
    &tune::FOUR_BAR_LINES_WITH_A_LONG_NOTE,
    &solos::SOLO_THAT_SINGS,
    &solos::SOLO_OF_FEW_LONG_NOTES,
    &solos::BENT_NOTES,
    &chords::FOUR_CHORD_LOOP,
    &feel::STRAIGHT_EIGHTHS,
    &sound::CLEAN_GUITAR,
    &sound::ECHO_ON_THE_LEAD,
    &together::TUNES_OCTAVE_LEFT_CLEAR,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 1] = [share(SongType::ContrastingVerseAndChorus, 100.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Abac, 50.0),
    share(PhraseStructure::Abab, 30.0),
    share(PhraseStructure::BuildToHook, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static ROCK_BALLAD_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ROCK_BALLAD,
    tempo: TempoLimits { slowest: 64, fastest: 80 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::NoteByNote,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SharedRhythm,
    pre_chorus_tune: Some(&BALLAD),
    contrast: ContrastStrengths {
        register: Strength::High,
        note_density: Strength::Medium,
        sustained_notes: Strength::High,
        instrumentation: Strength::High,
    },
    pre_chorus_share: PreChorusShare::Often,
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Ballad,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 2,
        verse: 3,
        pre_chorus: 5,
        chorus: 7,
        bridge: 4,
        solo: 9,
        ending: 6,
        peak: 10,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: CLEAN_GUITAR,
};
