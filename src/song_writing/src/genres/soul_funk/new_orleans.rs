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

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{FUNK_GENRE, NEW_ORLEANS};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_PIANO_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{
    hit, BarRouting, GuitarStyle, HitTone, KeysBandStyle, MemberStyle, MemberType, PlayerRole, Way,
};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::soul_funk::{
    PRE_CHORUS, THREE_CHORD, THREE_CHORD_BRIDGE, TWELVE_BAR, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::genres::strokes::{MUTED_UPBEATS, ONE_STRUM, SCRATCH, SCRATCH_SPARSE};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, BOOGIE_WALK, DOTTED_QUARTER, FOUR, HIGH_TRIAD_HELD,
    HORN_ANSWER_LATE, HORN_PUSH_TO_THREE, QUARTER, ROOT_AND_FIFTH_HALVES, ROOT_WITH_THE_KICK,
    TRIAD_HELD, TRIAD_OFFBEATS, TRIAD_QUARTERS, TWO_AND, VOICES_ANSWER,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::FUNK_AND_SOUL;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{Touch, TouchBar, L, N, P, S};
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

/// The first beat left empty, the fifth pushed on the and of two and held, then the octave on four: the retired
/// template's "syncopated tumbao".
static TUMBAO: Way = Way {
    hits: &[
        hit(TWO_AND, DOTTED_QUARTER, HitTone::Fifth, Touch::Accent),
        hit(FOUR, QUARTER, HitTone::Octave, Touch::Plain),
    ],
};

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

/// The cowbell on every beat, the first and third leaned on, which the template plays from the first section.
const COWBELL: (KitPieceKind, TouchBar) = (KitPieceKind::Cowbell, &[L, N, S, N, P, N, S, N]);

/// The drummer: the snare on two and four with the cowbell, then the template's second-line snare, then the hats in
/// quarters over it, then the ride, the kick on one and three throughout and, every other bar, the heavy fourth beat
/// on the kick and the snare together (the drumming research's second line, a figure of two bars).
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[N, N, N, N, N, N, N, N],
            others: &[COWBELL],
        },
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[L, S, S, L, S, L, P, S],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[N, N, N, N, N, N, N, N],
            others: &[COWBELL],
        },
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[L, S, S, L, S, L, P, S],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[COWBELL],
        },
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[L, S, S, L, S, L, P, S],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[COWBELL],
        },
    ],
    enters: [1, 4, 7, 9],
    gives_way: GivingWay::None,
    feel: DrumFeel::LaidBack,
    second_bar: &[
        (KitPieceKind::Kick, &[N, N, N, N, N, N, L, N]),
        (KitPieceKind::Snare, &[N, N, N, N, N, N, L, N]),
    ],
    fills: FillStyle::DownTheKit,
};

/// The muted guitarist: one chord rung, then scratches on the ands, then muting on the beat and sounding up on the
/// and, then the template's scratching. The retired soul rhythm player's third level: tight.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [Some(ONE_STRUM), Some(SCRATCH_SPARSE), Some(MUTED_UPBEATS), Some(SCRATCH)],
    spread: 6,
    loose_timing: 0,
};

/// The piano: short beat chords on the beats while light, then the offbeat chords as written, then the right hand's
/// repeated chords as hammered eighths, then the chord an octave up held (catalog 23's right hand, judgment).
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        Some(AccompanimentStyle::ShortBeatChords),
        None,
        Some(AccompanimentStyle::HammeredEighths),
        None,
    ],
};

static PLAYERS: [MemberStyle; 6] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: PIANO_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_OFFBEATS), Some(&TRIAD_HELD), Some(&HIGH_TRIAD_HELD)],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::KeysBand(&PIANO_FIGURES),
    },
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: MUTED_GUITAR,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 7, 10],
        accompaniment: BarRouting::Guitar(&GUITAR_STROKES),
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Short,
        player_type: MemberType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&HORN_PUSH_TO_THREE),
            Some(&HORN_ANSWER_LATE),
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
        ways: [None, Some(&VOICES_ANSWER), Some(&TRIAD_QUARTERS), Some(&HIGH_TRIAD_HELD)],
        enters: [6, 6, 7, 9],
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
            Some(&ROOT_AND_FIFTH_HALVES),
            Some(&ROOT_WITH_THE_KICK),
            Some(&TUMBAO),
            Some(&BOOGIE_WALK),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: BarRouting::AsWritten,
    },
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
    tune_sound: TUNE_GUITAR,
};
