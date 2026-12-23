// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! British invasion, as rough presets read from the retired rock template's row: a strummed guitar, a tambourine on
//! two and four, the kick on one, three and the and of three, roots and fifths on the bass, harmony voices in the
//! chorus and a guitar solo, at 126 to 150 beats a minute, in major keys with the flat seventh borrowed. The research
//! note (genres/ROCK.md) says only tight songs, sung harmonies and chords richer than three; every state, share and
//! the minor key's absence are judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{BRITISH_INVASION, ROCK};
use llamatron_music_theory::numeral::{KeyScale, FLAT_VII, I, II, III, IV, V, VI};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_VOICES_TRACK,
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
use crate::genres::keys::GUITAR_KEYS;
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::VERSE_DEPARTURE;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ChorusPresets, ScaleHarmony, Subgenre, TempoLimits, TypePresets};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, kick, percussion, second_lines,
    snare, solos, sound, together, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const STEEL_GUITAR: i64 = 26;
const LEAD_GUITAR: i64 = 31;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
const CLEAN_GUITAR: i64 = 28;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Weighted<ChordLoop>; 5] = [
    share(&[I, IV, I, V], 25.0),
    share(&[I, VI, IV, V], 25.0),
    share(&[I, FLAT_VII, IV, I], 20.0),
    share(&[I, III, IV, V], 15.0),
    share(&[I, IV, I, IV], 15.0),
];

static PRE_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[IV, IV, V, V], 60.0), share(&[II, II, V, V], 40.0)];

static CHORUS: [Weighted<ChordLoop>; 4] = [
    share(&[IV, V, I, I], 30.0),
    share(&[IV, V, I, VI], 30.0),
    share(&[IV, I, V, I], 25.0),
    share(&[IV, I, IV, V], 15.0),
];

static BRIDGE: [Weighted<ChordLoop>; 3] = [
    share(&[IV, IV, V, V], 40.0),
    share(&[II, V, II, V], 30.0),
    share(&[FLAT_VII, IV, FLAT_VII, V], 30.0),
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

/// The retired template's two forms with a chorus; its forms built on a middle eight, with no chorus, are refrain
/// forms the wizard cannot write yet.
static WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 10] = [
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

static SHORT: [FormSection; 6] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] = [share(&WITH_A_BRIDGE_AND_A_SOLO, 70.0), share(&SHORT, 30.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 70.0), share(EnergyCurve::HighEnergyChoruses, 30.0)];

/// The drummer: the hats in quarters, then the half-open hat in eighths accented on every beat over the kick on one,
/// the "and" of two, three and its "and" (the drumming styles' British beat, after Hurry, Phillips and Richards 2001:
/// a driving emphasis on all the beats), then the tambourine joining, then harder. General MIDI has no half-open hat:
/// the open hat stands for it.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::ONE_AND_PLAIN_THREE,
        &kick::PUSHED_BEFORE_AND_LOUD_AFTER_THREE,
        &kick::PUSHED_BEFORE_AND_LOUD_AFTER_THREE,
        &kick::PUSHED_BEFORE_AND_LOUD_AFTER_THREE,
    ],
    snare: [&snare::BACKBEAT_SOFT, &snare::BACKBEAT, &snare::BACKBEAT, &snare::BACKBEAT],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT,
        &cymbals::OPEN_HAT_IN_EIGHTHS_ON_EVERY_BEAT,
        &cymbals::OPEN_HAT_IN_EIGHTHS_ON_EVERY_BEAT,
        &cymbals::OPEN_HAT_IN_EIGHTHS_ON_EVERY_BEAT,
    ],
    percussion: [
        &percussion::NO_PERCUSSION,
        &percussion::NO_PERCUSSION,
        &percussion::TAMBOURINE_ON_TWO_AND_FOUR,
        &percussion::TAMBOURINE_ON_TWO_AND_FOUR,
    ],
    enters: [1, 4, 5, 8],
    gives_way: GivingWay::None,
    feel: &drum_feel::PLAYED_ON_THE_BEAT,
    fills: &fills::OVER_THE_TAMBOURINE,
};

static PLAYERS: [MemberStyle; 4] = [
    // The strummed guitar: half-note strums, then downstrokes on the beat, then the template's strum, then down
    // and up on every eighth. The spread and looseness are the retired rock rhythm player's second level.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        gives_way: GivingWay::Some,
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
            strum: &guitar::SPREAD_14_LOOSE_6,
        }),
        enters: [1, 4, 6, 7],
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
        enters: [1, 3, 7, 9],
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
        enters: [5, 6, 8, 9],
    },
    // The bass: the root held while light, the early two-feel, then the later pumping eighths, then root and
    // fifth up to the octave as written (catalog: 29 early, 30 later).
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
            &bass::TWO_FEEL,
            &bass::PUMPING_EIGHTHS,
            &bass::ROOT_FIFTH_TO_OCTAVE,
        ],
        guitar: None,
        enters: [1, 5, 7, 8],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 16] = [
    &cymbals::FEW_CRASHES,
    &fills::FEW_FILLS,
    &percussion::HANDCLAPS,
    &bass::LEAD_IN_NOTES,
    &bass::MELODIC,
    &guitar::BACKBEAT_CHOPS,
    &guitar::ARPEGGIOS,
    &tune::LONG_NOTES_OFF_THE_CHORD,
    &tune::STATEMENT_AGAIN_DEPARTURE_TITLE,
    &second_lines::HARMONY_LINE,
    &solos::TUNE_DECORATED,
    &chords::FLAT_SIDE_CHORDS,
    &chords::WRITERS_CHORDS,
    &feel::STRAIGHT_EIGHTHS,
    &sound::CLEAN_GUITAR,
    &together::TUNES_OCTAVE_LEFT_CLEAR,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] =
    [share(SongType::VerseAndRefrain, 60.0), share(SongType::ContrastingVerseAndChorus, 40.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Abab, 50.0),
    share(PhraseStructure::Abac, 30.0),
    share(PhraseStructure::Aaba, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

/// The orders the players come in by, with shares (judgment, from the arranging notes).
static ENTRY_ORDERS: [Weighted<EntryOrder>; 2] =
    [share(EntryOrder::ChordsBassDrums, 60.0), share(EntryOrder::DrumsBassChords, 40.0)];

pub(crate) static BRITISH_INVASION_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: BRITISH_INVASION,
    tempo: TempoLimits { slowest: 126, fastest: 150 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    by_type: TypePresets {
        chorus: Some(ChorusPresets {
            structures: WeightedChoices::new(&CHORUS_STRUCTURES),
            verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
            verse_link: VerseLink::SharedRhythm,
            pre_chorus_tune: Some(&VERSE_DEPARTURE),
        }),
        pre_chorus_share: Some(PreChorusShare::Rare),
        refrain_structures: Some(WeightedChoices::new(&REFRAIN_STRUCTURES)),
        twelve_bar_forms: None,
    },
    melody_method: MelodyMethod::Mixed,
    contrast: ContrastStrengths {
        register: Strength::Low,
        note_density: Strength::Low,
        sustained_notes: Strength::Low,
        instrumentation: Strength::Low,
    },
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 5,
        pre_chorus: 6,
        chorus: 7,
        bridge: 5,
        solo: 7,
        ending: 8,
        peak: 8,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    entry_orders: WeightedChoices::new(&ENTRY_ORDERS),
    first_entries: &[],
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: CLEAN_GUITAR,
};
