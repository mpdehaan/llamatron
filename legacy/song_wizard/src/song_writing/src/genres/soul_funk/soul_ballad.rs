// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Soul ballad, as rough presets read from the retired soul and funk template's row: a guitar picking the chord's
//! strings, an organ holding the chords, horns swelling once the song lifts, a saxophone answering and taking the
//! solo, backing voices on held vowels, roots with a climb on the bass, slow drums, at 54 to 68 beats a minute, in
//! major keys on the doo-wop and circle progressions. The research note (genres/SOUL_FUNK.md) gives keys first,
//! twelve-eight or slow four, the band swelling at the chorus. The band and the drums play on triplets, the drums in
//! twelve-eight (the drumming styles' soul ballad); its verse ends on the hook, and until the wizard writes refrain forms
//! each such verse is written as a verse and a four-bar chorus that holds the refrain. Every state and share is
//! judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{FUNK_GENRE, SOUL_BALLAD};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_ORGAN_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{GuitarMarks, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::entries::EntryOrder;
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::soul_funk::{
    CIRCLE, CIRCLE_BRIDGE, DOO_WOP, DOO_WOP_BRIDGE, PRE_CHORUS, STEPPING_UP, STEPPING_UP_BRIDGE,
    THREE_CHORD, THREE_CHORD_BRIDGE,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::BALLAD;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ChorusPresets, ScaleHarmony, Subgenre, TempoLimits, TypePresets};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    second_lines, snare, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const GUITAR: i64 = 28;
const ORGAN: i64 = 17;
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;
/// The bars of the chorus that holds a verse's refrain.
const REFRAIN_BARS: usize = 4;

static VERSE: [Weighted<ChordLoop>; 4] =
    [share(DOO_WOP, 40.0), share(CIRCLE, 25.0), share(THREE_CHORD, 20.0), share(STEPPING_UP, 15.0)];

static BRIDGE: [Weighted<ChordLoop>; 4] = [
    share(DOO_WOP_BRIDGE, 40.0),
    share(CIRCLE_BRIDGE, 25.0),
    share(THREE_CHORD_BRIDGE, 20.0),
    share(STEPPING_UP_BRIDGE, 15.0),
];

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

/// The retired template's forms, each verse followed by its refrain.
static VERSES_AND_A_BRIDGE_TWICE: [FormSection; 12] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Ending, 2),
];

static WITH_A_SOLO: [FormSection; 13] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Solo, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] =
    [share(&VERSES_AND_A_BRIDGE_TWICE, 60.0), share(&WITH_A_SOLO, 40.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::GradualBuild, 60.0), share(EnergyCurve::SteppedRise, 40.0)];

/// The drummer, in twelve-eight on the triplets (the drumming styles' soul ballad): a side stick under the hats loud,
/// ghost, ghost; then the snare, the kick on triplets 0, 5 and 6; then the ride on all twelve, the kick adding 10;
/// then the ride with ghost notes on the snare.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::SOFT_TRIPLET_PUSHES,
        &kick::TRIPLET_PUSHES,
        &kick::TRIPLET_PUSHES,
        &kick::TRIPLET_PUSHES,
    ],
    snare: [
        &snare::SIDE_STICK_EVEN,
        &snare::BACKBEAT,
        &snare::BACKBEAT,
        &snare::BACKBEAT_WITH_TRIPLET_GHOSTS,
    ],
    cymbals: [
        &cymbals::HATS_IN_TRIPLETS_LIGHT,
        &cymbals::HATS_IN_TRIPLETS_WITH_GHOSTS,
        &cymbals::RIDE_IN_TRIPLETS_WITH_GHOSTS,
        &cymbals::RIDE_IN_TRIPLETS_ON_EVERY_BEAT,
    ],
    percussion: [&percussion::NO_PERCUSSION; 4],
    enters: [1, 4, 7, 9],
    gives_way: GivingWay::Some,
    feel: &drum_feel::LAID_BACK,
    fills: &fills::REST_FOR_A_BEAT,
};

static PLAYERS: [MemberStyle; 6] = [
    // The guitarist: the strings picked a beat apart, then the template's picking up and down the chord, then
    // half-note strums, then the strum. The retired soul rhythm player's second level.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: GUITAR,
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
            strum: &guitar::SPREAD_12_LOOSE_8,
        }),
        enters: [1, 4, 6, 10],
    },
    // The organ: a chord held, then half-note chords as written, then quarter-note chords, then the chord an
    // octave up held (catalog: soul ballad, 12).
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
            &keyboard::TRIAD_HALVES,
            &keyboard::QUARTER_NOTE_CHORDS,
            &keyboard::HIGH_TRIAD_HELD,
        ],
        guitar: None,
        enters: [1, 5, 6, 9],
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Short,
        player_type: MemberType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        part: [&horns::OUT, &horns::TRIAD_HELD, &horns::TRIAD_HALVES, &horns::HIGH_TRIAD_HELD],
        guitar: None,
        enters: [5, 5, 7, 8],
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
        enters: [1, 3, 6, 8],
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        part: [&horns::OUT, &horns::TRIAD_HELD, &horns::TRIAD_HALVES, &horns::HIGH_TRIAD_HELD],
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
            &bass::ROOT_AND_FIFTH_HALVES,
            &bass::ROOT_CLIMB,
            &bass::ROOT_QUARTERS,
        ],
        guitar: None,
        enters: [1, 5, 7, 10],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 13] = [
    &kick::BEATS_ONE_AND_THREE,
    &fills::FILLS_IN_TRIPLETS,
    &bass::LEAD_IN_NOTES,
    &bass::TWELVE_EIGHT_BASS,
    &keyboard::TWELVE_TRIPLET_CHORDS,
    &keyboard::GOSPEL_PIANO,
    &horns::HORNS_THAT_SWELL,
    &tune::PUSHED_HOOK,
    &tune::TRIPLET_TUNE_WITH_TURNS,
    &tune::FOUR_BAR_LINES_WITH_A_LONG_NOTE,
    &chords::RICH_CHORDS_ON_SOME_CHORDS,
    &chords::CHURCH_COLOR,
    &feel::TWELVE_EIGHT,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] =
    [share(SongType::VerseAndRefrain, 60.0), share(SongType::ContrastingVerseAndChorus, 40.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 2] =
    [share(PhraseStructure::Abac, 60.0), share(PhraseStructure::BuildToHook, 40.0)];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

/// The orders the players come in by, with shares (judgment, from the arranging notes).
static ENTRY_ORDERS: [Weighted<EntryOrder>; 2] =
    [share(EntryOrder::ChordsBassDrums, 80.0), share(EntryOrder::ChordsDrumsBass, 20.0)];

pub(crate) static SOUL_BALLAD_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: SOUL_BALLAD,
    tempo: TempoLimits { slowest: 54, fastest: 68 },
    keys: WeightedChoices::new(&PIANO_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    by_type: TypePresets {
        chorus: Some(ChorusPresets {
            structures: WeightedChoices::new(&CHORUS_STRUCTURES),
            verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
            verse_link: VerseLink::SharedRhythm,
            pre_chorus_tune: Some(&BALLAD),
        }),
        pre_chorus_share: Some(PreChorusShare::Rare),
        refrain_structures: Some(WeightedChoices::new(&REFRAIN_STRUCTURES)),
        twelve_bar_forms: None,
    },
    melody_method: MelodyMethod::NoteByNote,
    contrast: ContrastStrengths {
        register: Strength::High,
        note_density: Strength::Low,
        sustained_notes: Strength::High,
        instrumentation: Strength::High,
    },
    grid: RhythmGrid::Triplets,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Ballad,
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 4,
        pre_chorus: 5,
        chorus: 7,
        bridge: 4,
        solo: 6,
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
