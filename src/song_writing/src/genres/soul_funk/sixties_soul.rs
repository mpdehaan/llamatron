// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sixties soul, as rough presets read from the retired soul and funk template's row: a guitar chopping on two and
//! four, a piano filling out to eighths, horns answering the singer, a saxophone taking the solo, answering voices, a
//! busy melodic bass, the snare on every beat with a tambourine, at 112 to 128 beats a minute, in major keys on the
//! two-chord vamp. The research note (genres/SOUL_FUNK.md, "Sixties Soul, More") gives a steady backbeat, horns
//! answering, a busy melodic bass, a snare or tambourine on every beat and I IV as the leading loop; the
//! template's sixteenths are folded onto eighths. Every state and share is judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{FUNK_GENRE, SIXTIES_SOUL};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_PIANO_TRACK, MSG_WIZARD_VOICES_TRACK,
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
    DOO_WOP, DOO_WOP_BRIDGE, PRE_CHORUS, STEPPING_UP, STEPPING_UP_BRIDGE, THREE_CHORD,
    THREE_CHORD_BRIDGE, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::FUNK_AND_SOUL;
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
const GUITAR: i64 = 28;
const PIANO: i64 = 1;
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 4;
const PIANO_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Weighted<ChordLoop>; 4] = [
    share(TWO_CHORD_VAMP, 30.0),
    share(THREE_CHORD, 25.0),
    share(DOO_WOP, 25.0),
    share(STEPPING_UP, 20.0),
];

static BRIDGE: [Weighted<ChordLoop>; 4] = [
    share(TWO_CHORD_BRIDGE, 30.0),
    share(THREE_CHORD_BRIDGE, 25.0),
    share(DOO_WOP_BRIDGE, 25.0),
    share(STEPPING_UP_BRIDGE, 20.0),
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

/// The retired template's forms, with its sixteen-bar verse.
static WITH_A_SOLO: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static SHORT: [FormSection; 7] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] =
    [share(&WITH_A_SOLO, 50.0), share(&WITH_A_BRIDGE, 30.0), share(&SHORT, 20.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 60.0), share(EnergyCurve::HighEnergyChoruses, 40.0)];

/// The drummer: a plain backbeat with the hats in quarters, then the plain backbeat with the hats in eighths, then the
/// template's snare on every beat with the tambourine on two and four, then the tambourine on every eighth (the
/// drumming research, corrected: the plain backbeat at least as common as the snare on every beat).
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::ONE_AND_PLAIN_THREE,
        &kick::PUSH_TO_THREE,
        &kick::PUSH_TO_THREE,
        &kick::PUSH_TO_THREE,
    ],
    snare: [&snare::BACKBEAT, &snare::BACKBEAT, &snare::ON_EVERY_BEAT, &snare::ON_EVERY_BEAT],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT,
        &cymbals::HATS_IN_EIGHTHS,
        &cymbals::HATS_IN_EIGHTHS,
        &cymbals::HATS_IN_EIGHTHS,
    ],
    percussion: [
        &percussion::NO_PERCUSSION,
        &percussion::NO_PERCUSSION,
        &percussion::TAMBOURINE_ON_THE_BEAT,
        &percussion::TAMBOURINE_IN_EIGHTHS,
    ],
    enters: [1, 4, 6, 9],
    gives_way: GivingWay::None,
    feel: &drum_feel::SNARE_BEHIND,
    fills: &fills::OVER_THE_TAMBOURINE,
};

static PLAYERS: [MemberStyle; 6] = [
    // The guitarist: one chord rung, then the template's chops on two and four, then chops with a pickup, then
    // the strum. The retired soul rhythm player's second level.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        part: [
            &guitar::ONE_STRUM,
            &guitar::CHOPS_TWO_FOUR,
            &guitar::CHOPS_WITH_PICKUP,
            &guitar::FOLK_STRUM,
        ],
        guitar: Some(GuitarMarks {
            voicing: [&guitar::TRIAD_RINGING; 4],
            strum: &guitar::SPREAD_12_LOOSE_8,
        }),
        enters: [1, 4, 7, 8],
    },
    // The piano: a chord held while light, then short beat chords, then quarter-note chords over the low root
    // on one and three, then the chord in eighths as written (catalog: soul, 12).
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: PIANO_OCTAVE,
        part: [
            &keyboard::TRIAD_HELD,
            &keyboard::SHORT_BEAT_CHORDS,
            &keyboard::QUARTER_NOTE_CHORDS,
            &keyboard::TRIAD_EIGHTHS,
        ],
        guitar: None,
        enters: [1, 5, 6, 8],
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
        enters: [1, 3, 5, 9],
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        part: [&horns::OUT, &horns::VOICES_ANSWER, &horns::TRIAD_QUARTERS, &horns::HIGH_TRIAD_HELD],
        guitar: None,
        enters: [6, 6, 8, 9],
    },
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: BASS_OCTAVE,
        part: [
            &bass::ROOT_AND_FIFTH_SPACED,
            &bass::ROOT_AND_FIFTH_WITH_PICKUPS,
            &bass::MELODIC_BUSY,
            &bass::MELODIC_BUSY_HIGH,
        ],
        guitar: None,
        enters: [1, 3, 6, 7],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 17] = [
    &snare::GHOST_NOTES,
    &percussion::HANDCLAPS,
    &bass::LOCKED_TO_KICK,
    &bass::TWO_BAR_BASS_FIGURE,
    &keyboard::ANSWERING_CHORDS,
    &horns::HORNS_IN_UNISON_LINES,
    &tune::TITLE_AND_ANSWER,
    &tune::PUSHED_HOOK,
    &second_lines::LEAD_ANSWERS,
    &second_lines::HORNS_ANSWER,
    &second_lines::GUITAR_AND_ORGAN_TOGETHER,
    &second_lines::SLIDING_SIXTHS,
    &chords::THREE_PLAIN_CHORDS,
    &feel::STRAIGHT_EIGHTHS,
    &sound::CLEAN_GUITAR,
    &sound::ORGAN_THROUGH_A_TURNING_SPEAKER,
    &together::PARTS_IN_EACH_OTHERS_GAPS,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] =
    [share(SongType::VerseAndChorusOneProgression, 60.0), share(SongType::VerseAndRefrain, 40.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Abab, 50.0),
    share(PhraseStructure::Chant, 30.0),
    share(PhraseStructure::Aaaa, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 2] =
    [share(PhraseStructure::AlternatingRefrain, 60.0), share(PhraseStructure::EndsOnRefrain, 40.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

/// The orders the players come in by, with shares (judgment, from the arranging notes).
static ENTRY_ORDERS: [Weighted<EntryOrder>; 2] =
    [share(EntryOrder::ChordsBassDrums, 50.0), share(EntryOrder::DrumsBassChords, 50.0)];

pub(crate) static SIXTIES_SOUL_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: SIXTIES_SOUL,
    tempo: TempoLimits { slowest: 112, fastest: 128 },
    keys: WeightedChoices::new(&PIANO_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    by_type: TypePresets {
        chorus: Some(ChorusPresets {
            structures: WeightedChoices::new(&CHORUS_STRUCTURES),
            verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
            verse_link: VerseLink::SimplifiedHook,
            pre_chorus_tune: Some(&FUNK_AND_SOUL),
        }),
        pre_chorus_share: Some(PreChorusShare::Sometimes),
        refrain_structures: Some(WeightedChoices::new(&REFRAIN_STRUCTURES)),
        twelve_bar_forms: None,
    },
    melody_method: MelodyMethod::PhraseBased,
    contrast: ContrastStrengths {
        register: Strength::Medium,
        note_density: Strength::Low,
        sustained_notes: Strength::Low,
        instrumentation: Strength::Medium,
    },
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Soul,
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 5,
        pre_chorus: 6,
        chorus: 7,
        bridge: 6,
        solo: 7,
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
