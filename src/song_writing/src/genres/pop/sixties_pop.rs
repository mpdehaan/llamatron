// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sixties pop, as rough presets read from the retired sixties template's row: a strummed guitar, an organ on every
//! beat once the song lifts, a flute answering with a little run and taking the solo, block harmony voices, a bass
//! walking down from the octave, light bouncing drums with a tambourine on two and four, at 116 to 136 beats a minute,
//! in bright major keys. The research note (genres/SIXTIES_POP.md) says only bright major keys, stacked voices, light
//! and bouncing; every state and share is judgment, and the template's light swing is not written yet.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{POP, SIXTIES_POP};
use llamatron_music_theory::numeral::{KeyScale, V};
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
use crate::genres::pop::{
    CIRCLE_BRIDGE, CIRCLE_CHORUS, CIRCLE_VERSE, FALLING_BASS_BRIDGE, FALLING_BASS_CHORUS,
    FALLING_BASS_VERSE, FLAT_SEVEN_BRIDGE, FLAT_SEVEN_CHORUS, FLAT_SEVEN_VERSE, PRE_CHORUS,
    STEPPING_UP_BRIDGE, STEPPING_UP_CHORUS, STEPPING_UP_VERSE,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::VERSE_DEPARTURE;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    second_lines, snare, solos, sound, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const STEEL_GUITAR: i64 = 26;
const ORGAN: i64 = 19;
const FLUTE: i64 = 74;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Weighted<ChordLoop>; 4] = [
    share(FLAT_SEVEN_VERSE, 25.0),
    share(FALLING_BASS_VERSE, 25.0),
    share(CIRCLE_VERSE, 25.0),
    share(STEPPING_UP_VERSE, 25.0),
];

static CHORUS: [Weighted<ChordLoop>; 4] = [
    share(FLAT_SEVEN_CHORUS, 25.0),
    share(FALLING_BASS_CHORUS, 25.0),
    share(CIRCLE_CHORUS, 25.0),
    share(STEPPING_UP_CHORUS, 25.0),
];

static BRIDGE: [Weighted<ChordLoop>; 4] = [
    share(FLAT_SEVEN_BRIDGE, 25.0),
    share(FALLING_BASS_BRIDGE, 25.0),
    share(CIRCLE_BRIDGE, 25.0),
    share(STEPPING_UP_BRIDGE, 25.0),
];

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
static WITH_A_BRIDGE_AND_A_BREAK: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BREAK: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&WITH_A_BRIDGE_AND_A_BREAK, 50.0),
    share(&WITH_A_BRIDGE, 30.0),
    share(&WITH_A_BREAK, 20.0),
];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 65.0), share(EnergyCurve::HighEnergyChoruses, 35.0)];

/// The drummer: a side stick and the hats in quarters, then the template's light bouncing kick with the hats in
/// eighths, then the tambourine on two and four, then the tambourine on every eighth.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::ONE_AND_THREE,
        &kick::SOFT_PUSH_TO_THREE,
        &kick::SOFT_PUSH_TO_THREE,
        &kick::SOFT_PUSH_TO_THREE,
    ],
    snare: [&snare::SIDE_STICK_EVEN, &snare::BACKBEAT, &snare::BACKBEAT, &snare::BACKBEAT],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT,
        &cymbals::HATS_IN_EIGHTHS,
        &cymbals::HATS_IN_EIGHTHS,
        &cymbals::HATS_IN_EIGHTHS,
    ],
    percussion: [
        &percussion::NO_PERCUSSION,
        &percussion::NO_PERCUSSION,
        &percussion::TAMBOURINE_ON_TWO_AND_FOUR,
        &percussion::TAMBOURINE_IN_EIGHTHS,
    ],
    enters: [1, 4, 7, 10],
    gives_way: GivingWay::None,
    feel: &drum_feel::PLAYED_ON_THE_BEAT,
    fills: &fills::OVER_THE_TAMBOURINE,
};

static PLAYERS: [MemberStyle; 5] = [
    // The strummed guitar: half-note strums, then downstrokes on the beat, then the template's strum, then down
    // and up on every eighth. The retired sixties rhythm player's second level.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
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
        enters: [1, 4, 6, 9],
    },
    // The organ: a pad held while light, then short beat chords, then quarter-note chords, then the chord an
    // octave up held (catalog: sixties pop, 12 and block chords).
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ORGAN,
        gives_way: GivingWay::None,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        part: [
            &keyboard::TRIAD_HELD,
            &keyboard::SHORT_BEAT_CHORDS,
            &keyboard::QUARTER_NOTE_CHORDS,
            &keyboard::HIGH_TRIAD_HELD,
        ],
        guitar: None,
        enters: [3, 5, 7, 9],
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: FLUTE,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        part: [
            &second_lines::OUT,
            &second_lines::LITTLE_RUN_UP,
            &second_lines::ANSWER_RISING,
            &second_lines::ANSWER_FALLING,
        ],
        guitar: None,
        enters: [1, 6, 7, 9],
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        part: [
            &horns::TRIAD_HELD,
            &horns::TRIAD_HALVES,
            &horns::TRIAD_QUARTERS,
            &horns::HIGH_TRIAD_HELD,
        ],
        guitar: None,
        enters: [5, 6, 7, 9],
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
            &bass::ROOT_AND_FIFTH_WITH_PICKUPS,
            &bass::WALKING_DOWN,
            &bass::ROOT_FIFTH_TO_OCTAVE,
        ],
        guitar: None,
        enters: [1, 4, 6, 9],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 15] = [
    &cymbals::FEW_CRASHES,
    &fills::FEW_FILLS,
    &percussion::HANDCLAPS,
    &bass::LEAD_IN_NOTES,
    &bass::MELODIC,
    &guitar::ARPEGGIOS,
    &tune::LONG_NOTES_OFF_THE_CHORD,
    &second_lines::HARMONY_LINE,
    &second_lines::STACKED_HARMONY,
    &solos::TUNE_DECORATED,
    &chords::RICH_CHORDS_ON_SOME_CHORDS,
    &chords::WRITERS_CHORDS,
    &feel::STRAIGHT_EIGHTHS,
    &feel::BOUNCE,
    &sound::CLEAN_GUITAR,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 1] = [share(SongType::ContrastingVerseAndChorus, 100.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Abab, 50.0),
    share(PhraseStructure::Aaaa, 30.0),
    share(PhraseStructure::Abac, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static SIXTIES_POP_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: SIXTIES_POP,
    tempo: TempoLimits { slowest: 116, fastest: 136 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::NoteByNote,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SharedRhythm,
    pre_chorus_tune: Some(&VERSE_DEPARTURE),
    contrast: ContrastStrengths {
        register: Strength::Medium,
        note_density: Strength::Low,
        sustained_notes: Strength::Medium,
        instrumentation: Strength::Medium,
    },
    pre_chorus_share: PreChorusShare::Sometimes,
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Pop,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 4,
        pre_chorus: 5,
        chorus: 7,
        bridge: 5,
        solo: 6,
        ending: 6,
        peak: 8,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: TUNE_GUITAR,
};
