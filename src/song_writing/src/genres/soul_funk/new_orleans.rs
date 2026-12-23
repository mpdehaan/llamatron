// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! New orleans, as rough presets read from the retired soul and funk template's row: a piano forward, a muted guitar
//! scratching, horns answering the singer, a saxophone taking the solo, answering voices, a syncopated bass that
//! leaves the first beat empty, the snare rolling on a second-line march with a cowbell throughout, twelve-bar verses
//! and solos, at 88 to 104 beats a minute, in major keys. The research note (genres/SOUL_FUNK.md) gives a rolling,
//! marching snare feel between straight and swung and the piano forward; the swing and the template's sixteenths are
//! not written yet, and its form of verses in a row is written as twelve-bar choruses. Every state and share is
//! judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{FUNK_GENRE, NEW_ORLEANS};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_PIANO_TRACK, MSG_WIZARD_VOICES_TRACK,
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
use crate::genres::keys::PIANO_KEYS;
use crate::genres::soul_funk::{
    PRE_CHORUS, THREE_CHORD, THREE_CHORD_BRIDGE, TWELVE_BAR, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::FUNK_AND_SOUL;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    riffs, second_lines, snare, solos, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const PIANO: i64 = 1;
const MUTED_GUITAR: i64 = 29;
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const PIANO_OCTAVE: i64 = 4;
const GUITAR_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;
/// The bars of a twelve-bar verse, chorus or solo.
const TWELVE_BARS: usize = 12;

static VERSE: [Weighted<ChordLoop>; 3] =
    [share(TWELVE_BAR, 35.0), share(THREE_CHORD, 35.0), share(TWO_CHORD_VAMP, 30.0)];

static BRIDGE: [Weighted<ChordLoop>; 2] =
    [share(THREE_CHORD_BRIDGE, 55.0), share(TWO_CHORD_BRIDGE, 45.0)];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&VERSE),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&VERSE),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's forms, every verse, chorus and solo twelve bars.
static WITH_A_SOLO: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, TWELVE_BARS),
    section(SectionKind::Verse, TWELVE_BARS),
    section(SectionKind::Chorus, TWELVE_BARS),
    section(SectionKind::Verse, TWELVE_BARS),
    section(SectionKind::Solo, TWELVE_BARS),
    section(SectionKind::Chorus, TWELVE_BARS),
    section(SectionKind::Chorus, TWELVE_BARS),
    section(SectionKind::Ending, 2),
];

static CHORUSES_IN_A_ROW: [FormSection; 7] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, TWELVE_BARS),
    section(SectionKind::Chorus, TWELVE_BARS),
    section(SectionKind::Solo, TWELVE_BARS),
    section(SectionKind::Chorus, TWELVE_BARS),
    section(SectionKind::Chorus, TWELVE_BARS),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] = [share(&WITH_A_SOLO, 60.0), share(&CHORUSES_IN_A_ROW, 40.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 55.0), share(EnergyCurve::Steady, 45.0)];

/// The drummer: the snare on two and four with the cowbell, then the template's second-line snare, then the hats in
/// quarters over it, then the ride, the kick on one and three throughout and, every other bar, the heavy fourth beat
/// on the kick and the snare together (the drumming research's second line, a figure of two bars).
const DRUMS: DrumStyle = DrumStyle {
    kick: [&kick::ONE_AND_THREE_THEN_HEAVY_FOUR; 4],
    snare: [
        &snare::BACKBEAT_HEAVY_FOUR,
        &snare::STREET_ROLL,
        &snare::STREET_ROLL,
        &snare::STREET_ROLL,
    ],
    cymbals: [
        &cymbals::NO_CYMBAL,
        &cymbals::NO_CYMBAL,
        &cymbals::HATS_ON_THE_BEAT,
        &cymbals::RIDE_IN_EIGHTHS,
    ],
    percussion: [&percussion::COWBELL_ON_THE_BEAT; 4],
    enters: [1, 4, 7, 9],
    gives_way: GivingWay::None,
    feel: &drum_feel::LAID_BACK,
    fills: &fills::DOWN_THE_KIT,
};

static PLAYERS: [MemberStyle; 6] = [
    // The piano: short beat chords on the beats while light, then the offbeat chords as written, then the right
    // hand's repeated chords as hammered eighths, then the chord an octave up held (catalog 23's right hand,
    // judgment).
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: PIANO_OCTAVE,
        part: [
            &keyboard::SHORT_BEAT_CHORDS,
            &keyboard::TRIAD_OFFBEATS,
            &keyboard::HAMMERED_EIGHTHS,
            &keyboard::HIGH_TRIAD_HELD,
        ],
        guitar: None,
        enters: [1, 5, 7, 9],
    },
    // The muted guitarist: one chord rung, then scratches on the ands, then muting on the beat and sounding up
    // on the and, then the template's scratching. The retired soul rhythm player's third level: tight.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: MUTED_GUITAR,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: GUITAR_OCTAVE,
        part: [
            &guitar::ONE_STRUM,
            &guitar::SCRATCH_SPARSE,
            &guitar::MUTED_UPBEATS,
            &guitar::SCRATCH,
        ],
        guitar: Some(GuitarMarks {
            voicing: [&guitar::TRIAD_RINGING; 4],
            strum: &guitar::SPREAD_6_LOOSE_0,
        }),
        enters: [1, 4, 7, 10],
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Short,
        player_type: MemberType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        part: [
            &horns::TRIAD_HELD,
            &horns::HORN_PUSH_TO_THREE,
            &horns::HORN_ANSWER_LATE,
            &horns::HIGH_TRIAD_HELD,
        ],
        guitar: None,
        enters: [6, 6, 7, 9],
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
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
        gives_way: GivingWay::None,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        part: [&horns::OUT, &horns::VOICES_ANSWER, &horns::TRIAD_QUARTERS, &horns::HIGH_TRIAD_HELD],
        guitar: None,
        enters: [6, 6, 7, 9],
    },
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        part: [
            &bass::ROOT_AND_FIFTH_HALVES,
            &bass::ROOT_WITH_THE_KICK,
            &bass::FIFTH_THEN_OCTAVE_LATE,
            &bass::BOOGIE_WALK,
        ],
        guitar: None,
        enters: [1, 5, 7, 10],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 13] = [
    &kick::SYNCOPATED,
    &fills::LONG_DENSE_FILLS,
    &bass::THREE_PLACE_BASS,
    &keyboard::TWO_HANDS_TWO_RHYTHMS,
    &horns::HORNS_IN_UNISON_LINES,
    &riffs::THREE_THREE_TWO,
    &tune::TITLE_AND_ANSWER,
    &second_lines::HORNS_ANSWER,
    &second_lines::GUITAR_AND_ORGAN_TOGETHER,
    &solos::TWO_PLAYERS_TRADE,
    &solos::FIGURE_THAT_SHIFTS,
    &chords::THREE_PLAIN_CHORDS,
    &feel::LIGHT_SWING_ON_THE_SIXTEENTHS,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 1] = [share(SongType::TwelveBar, 100.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 1] = [share(PhraseStructure::Aaba, 100.0)];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 2] =
    [share(TwelveBarForm::StopTimeRefrain, 60.0), share(TwelveBarForm::SungLines, 40.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static NEW_ORLEANS_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: NEW_ORLEANS,
    tempo: TempoLimits { slowest: 88, fastest: 104 },
    keys: WeightedChoices::new(&PIANO_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::PhraseBased,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SimplifiedHook,
    pre_chorus_tune: Some(&FUNK_AND_SOUL),
    contrast: ContrastStrengths {
        register: Strength::None,
        note_density: Strength::None,
        sustained_notes: Strength::None,
        instrumentation: Strength::Low,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::Never,
    swing: Swing::Eighths(58),
    solo: SoloStyle::Soul,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 5,
        verse: 5,
        pre_chorus: 6,
        chorus: 7,
        bridge: 6,
        solo: 7,
        ending: 7,
        peak: 9,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: TUNE_GUITAR,
};
