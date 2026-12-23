// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Orchestral pop, as rough presets read from the retired sixties template's row: a strummed guitar and a piano
//! doubling each other, strings holding the chords, a saxophone answering and taking the solo, block harmony voices,
//! roots and fifths on the bass, the baion beat with a tambourine on every eighth growing into a huge backbeat, at
//! 104 to 120 beats a minute, in major keys on the doo-wop and circle progressions. The research note
//! (genres/SIXTIES_POP.md) gives many players doubling each other into one thick sound, castanets and tambourine,
//! and a huge backbeat; the castanets are not in the kit yet. Every state and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{ORCHESTRAL_POP, POP};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
    MSG_WIZARD_STRINGS_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{BarRouting, GuitarStyle, KeysBandStyle, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::pop::{
    CIRCLE_BRIDGE, CIRCLE_CHORUS, CIRCLE_VERSE, DOO_WOP_BRIDGE, DOO_WOP_CHORUS, DOO_WOP_VERSE,
    PRE_CHORUS, THREE_CHORD_BRIDGE, THREE_CHORD_CHORUS, THREE_CHORD_VERSE,
};
use crate::genres::strokes::{DOWN_UP_EIGHTHS, FOLK_STRUM, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_EIGHTHS, HIGH_TRIAD_HELD, ROOT_AND_FIFTH,
    ROOT_AND_FIFTH_SPACED, ROOT_FIFTH_TO_OCTAVE, ROOT_HELD, TRIAD_HALVES, TRIAD_HELD,
    TRIAD_QUARTERS,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::VERSE_DEPARTURE;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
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
    bars: [
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: KitPieceKind::SideStick,
            backbeat_beats: &[N, N, N, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[
                (KitPieceKind::Tambourine, &[N, N, N, N, N, N, L, N]),
                (KitPieceKind::Clap, &[N, N, N, N, N, N, L, N]),
            ],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(KitPieceKind::Tambourine, &[S, S, L, S, S, S, L, S])],
        },
    ],
    enters: [1, 4, 7, 10],
    gives_way: GivingWay::None,
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::WithSteadyTambourine,
};

/// The strummed guitar: half-note strums, then downstrokes on the beat, then the template's strum, then down and up
/// on every eighth. The retired sixties rhythm player's second level.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(HALF_STRUMS), Some(QUARTER_DOWNS), Some(FOLK_STRUM), Some(DOWN_UP_EIGHTHS)],
    spread: 12,
    loose_timing: 6,
};

/// The piano: a chord held while light, then short beat chords, then hammered eighths, then the hammered chord an
/// octave up as written (catalog: sixties pop, 13 and block chords).
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::HammeredEighths),
        None,
    ],
};

static PLAYERS: [MemberStyle; 6] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: PIANO_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&HIGH_TRIAD_EIGHTHS)],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::KeysBand(&PIANO_FIGURES),
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_STRINGS_TRACK,
        sound: STRINGS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: STRINGS_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HALVES),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [6, 6, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        gives_way: GivingWay::None,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, Some(&TRIAD_HELD), Some(&TRIAD_QUARTERS), Some(&HIGH_TRIAD_HELD)],
        enters: [5, 5, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_AND_FIFTH_SPACED),
            Some(&ROOT_AND_FIFTH),
            Some(&ROOT_FIFTH_TO_OCTAVE),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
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

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static ORCHESTRAL_POP_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: ORCHESTRAL_POP,
    tempo: TempoLimits { slowest: 104, fastest: 120 },
    keys: WeightedChoices::new(&PIANO_KEYS),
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
        sustained_notes: Strength::High,
        instrumentation: Strength::High,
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
        pre_chorus: 6,
        chorus: 8,
        bridge: 5,
        solo: 5,
        ending: 6,
        peak: 10,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
