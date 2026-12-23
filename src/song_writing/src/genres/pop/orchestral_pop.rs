// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Orchestral pop, as rough presets read from the retired sixties template's row: a strummed guitar and a piano
//! doubling each other, strings holding the chords, a saxophone answering and taking the solo, block harmony voices,
//! roots and fifths on the bass, the baion beat with a tambourine on every eighth growing into a huge backbeat, at
//! 104 to 120 beats a minute, in major keys on the doo-wop and circle progressions. The research note
//! (genres/SIXTIES_POP.md) gives many players doubling each other into one thick sound, castanets and tambourine,
//! and a huge backbeat; the castanets are not in the kit yet. Every state and share is judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{ORCHESTRAL_POP, POP};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
    MSG_WIZARD_STRINGS_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{GuitarMarks, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::entries::{EntryOrder, FirstEntry};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::pop::{
    CIRCLE_BRIDGE, CIRCLE_CHORUS, CIRCLE_VERSE, DOO_WOP_BRIDGE, DOO_WOP_CHORUS, DOO_WOP_VERSE,
    PRE_CHORUS, THREE_CHORD_BRIDGE, THREE_CHORD_CHORUS, THREE_CHORD_VERSE,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::VERSE_DEPARTURE;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ChorusPresets, ScaleHarmony, Subgenre, TempoLimits, TypePresets};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    second_lines, snare, sound, together, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const STEEL_GUITAR: i64 = 26;
const PIANO: i64 = 1;
const STRINGS: i64 = 49;
const SAXOPHONE: i64 = 67;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const PIANO_OCTAVE: i64 = 4;
const STRINGS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Weighted<ChordLoop>; 3] =
    [share(DOO_WOP_VERSE, 50.0), share(THREE_CHORD_VERSE, 25.0), share(CIRCLE_VERSE, 25.0)];

static CHORUS: [Weighted<ChordLoop>; 3] =
    [share(DOO_WOP_CHORUS, 50.0), share(THREE_CHORD_CHORUS, 25.0), share(CIRCLE_CHORUS, 25.0)];

static BRIDGE: [Weighted<ChordLoop>; 3] =
    [share(DOO_WOP_BRIDGE, 50.0), share(THREE_CHORD_BRIDGE, 25.0), share(CIRCLE_BRIDGE, 25.0)];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&VERSE),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&CHORUS),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's forms.
static TWO_VERSES_FIRST_AND_A_BREAK: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static SHORT: [FormSection; 7] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] =
    [share(&TWO_VERSES_FIRST_AND_A_BREAK, 50.0), share(&WITH_A_BRIDGE, 30.0), share(&SHORT, 20.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 55.0), share(EnergyCurve::GradualBuild, 45.0)];

/// The drummer: the template's baion, the snare on four alone and the hats in quarters, then the hats in eighths,
/// then the tambourine on every eighth, then the snare on two and four as well, a huge backbeat.
const DRUMS: DrumStyle = DrumStyle {
    kick: [&kick::LOUD_PUSH_TO_THREE; 4],
    snare: [
        &snare::SIDE_STICK_ON_FOUR,
        &snare::BACKBEAT_ON_FOUR,
        &snare::BACKBEAT_ON_FOUR,
        &snare::BACKBEAT,
    ],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT,
        &cymbals::HATS_IN_EIGHTHS,
        &cymbals::HATS_IN_EIGHTHS,
        &cymbals::HATS_IN_EIGHTHS,
    ],
    percussion: [
        &percussion::NO_PERCUSSION,
        &percussion::NO_PERCUSSION,
        &percussion::TAMBOURINE_AND_CLAP_ON_FOUR,
        &percussion::TAMBOURINE_IN_EIGHTHS,
    ],
    enters: [1, 4, 7, 10],
    gives_way: GivingWay::None,
    feel: &drum_feel::PLAYED_ON_THE_BEAT,
    fills: &fills::OVER_THE_TAMBOURINE,
};

static PLAYERS: [MemberStyle; 6] = [
    // The strummed guitar: half-note strums, then downstrokes on the beat, then the template's strum, then down
    // and up on every eighth. The retired sixties rhythm player's second level.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        part: [
            &guitar::HALF_STRUMS,
            &guitar::QUARTER_DOWNS,
            &guitar::FOLK_STRUM,
            &guitar::DOWN_UP_EIGHTHS,
        ],
        guitar: Some(GuitarMarks {
            voicing: [&guitar::TRIAD_RINGING; 4],
            strum: &guitar::SPREAD_12_LOOSE_6,
        }),
        enters: [1, 4, 5, 9],
    },
    // The piano: a chord held while light, then short beat chords, then hammered eighths, then the hammered
    // chord an octave up as written (catalog: sixties pop, 13 and block chords).
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: PIANO_OCTAVE,
        part: [
            &keyboard::TRIAD_HELD,
            &keyboard::SHORT_BEAT_CHORDS,
            &keyboard::HAMMERED_EIGHTHS,
            &keyboard::HIGH_TRIAD_EIGHTHS,
        ],
        guitar: None,
        enters: [1, 5, 7, 8],
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_STRINGS_TRACK,
        sound: STRINGS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: STRINGS_OCTAVE,
        part: [
            &horns::TRIAD_HELD,
            &horns::TRIAD_HALVES,
            &horns::TRIAD_QUARTERS,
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
        part: [&horns::OUT, &horns::TRIAD_HELD, &horns::TRIAD_QUARTERS, &horns::HIGH_TRIAD_HELD],
        guitar: None,
        enters: [5, 5, 8, 9],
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
            &bass::ROOT_HELD,
            &bass::ROOT_AND_FIFTH_SPACED,
            &bass::ROOT_AND_FIFTH_WITH_PICKUPS,
            &bass::ROOT_FIFTH_TO_OCTAVE,
        ],
        guitar: None,
        enters: [1, 4, 6, 8],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 16] = [
    &kick::BIG_ROOM_FIGURE,
    &cymbals::FEW_CRASHES,
    &fills::TIMPANI_ROLL,
    &percussion::LAYERS_OF_PERCUSSION,
    &bass::FALLING_BASS,
    &bass::BASS_DOUBLED_AN_OCTAVE_UP,
    &keyboard::CHORD_PARTS_DOUBLED_IN_OCTAVES,
    &horns::STRINGS_IN_LONG_HIGH_LINES,
    &tune::QUARTER_NOTE_TRIPLETS,
    &second_lines::HARMONY_LINE,
    &second_lines::ECHO_OF_THE_HOOK,
    &chords::RICH_CHORDS_ON_SOME_CHORDS,
    &chords::WRITERS_CHORDS,
    &feel::STRAIGHT_EIGHTHS,
    &sound::ONE_LARGE_ROOM,
    &together::TUNES_OCTAVE_LEFT_CLEAR,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] =
    [share(SongType::ContrastingVerseAndChorus, 60.0), share(SongType::VerseAndRefrain, 40.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Aaaa, 50.0),
    share(PhraseStructure::Aaab, 30.0),
    share(PhraseStructure::Abac, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

/// The orders the players come in by, with shares (judgment, from the arranging notes).
static ENTRY_ORDERS: [Weighted<EntryOrder>; 2] =
    [share(EntryOrder::DrumsBassChords, 70.0), share(EntryOrder::ChordsBassDrums, 30.0)];

/// The first section each player that is saved for later comes in at.
static FIRST_ENTRIES: [FirstEntry; 1] =
    [FirstEntry { track: MSG_WIZARD_GUITAR_TRACK, part: SectionKind::Verse, number: 2 }];

pub(crate) static ORCHESTRAL_POP_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: ORCHESTRAL_POP,
    tempo: TempoLimits { slowest: 104, fastest: 120 },
    keys: WeightedChoices::new(&PIANO_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    by_type: TypePresets {
        chorus: Some(ChorusPresets {
            structures: WeightedChoices::new(&CHORUS_STRUCTURES),
            verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
            verse_link: VerseLink::SharedRhythm,
            pre_chorus_tune: Some(&VERSE_DEPARTURE),
        }),
        pre_chorus_share: Some(PreChorusShare::Sometimes),
        refrain_structures: Some(WeightedChoices::new(&REFRAIN_STRUCTURES)),
        twelve_bar_forms: None,
    },
    melody_method: MelodyMethod::NoteByNote,
    contrast: ContrastStrengths {
        register: Strength::Medium,
        note_density: Strength::Low,
        sustained_notes: Strength::High,
        instrumentation: Strength::High,
    },
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Pop,
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 4,
        pre_chorus: 6,
        chorus: 8,
        bridge: 5,
        solo: 5,
        ending: 6,
        peak: 10,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    entry_orders: WeightedChoices::new(&ENTRY_ORDERS),
    first_entries: &FIRST_ENTRIES,
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: TUNE_GUITAR,
};
