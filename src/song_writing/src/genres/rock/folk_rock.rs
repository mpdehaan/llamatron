// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Folk rock, as rough presets read from the retired rock template's row: a clean guitar picking the chord's strings
//! one by one, then strumming, light drums with a tambourine, roots and fifths on the bass, harmony voices in the
//! chorus and a sparing lead guitar, at 108 to 132 beats a minute, in major keys with the flat seventh borrowed and,
//! now and then, a minor key. The research note (genres/ROCK.md, "Country Rock and Folk Rock") gives the picked or
//! strummed guitar first, light drums, a sparing lead, stacked close harmonies and held endings; every state and
//! share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::constants::generators::{
    BACKUP_SINGERS, BASSIST, LEAD_GUITARIST, RHYTHM_GUITARIST,
};
use llamatron_model::schema::tables::constants::genres::{FOLK_ROCK, ROCK};
use llamatron_music_theory::numeral::{KeyScale, FLAT_VI, FLAT_VII, I, IV, V, VI, VII};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{BarRouting, GuitarStyle, Job, KeysBandStyle, MemberStyle, MemberType};
use crate::chart::SectionKind;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{Arc, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::strokes::{ARPEGGIO_UP_DOWN, DOWN_UP_EIGHTHS, FOLK_STRUM, PICKED_HALVES};
use crate::genres::ways::{
    ANSWER_AT_THE_END, HIGH_TRIAD_HELD, ROOT_AND_FIFTH, ROOT_FIFTH_TO_OCTAVE, ROOT_HELD,
    TRIAD_HELD, VOICES_ANSWER,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::SIXTIES_POP;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::HookBorrowing;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const CLEAN_GUITAR: i64 = 28;
const LEAD_GUITAR: i64 = 31;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static MAJOR_VERSE: [Weighted<ChordLoop>; 4] = [
    share(&[I, FLAT_VII, IV, I], 35.0),
    share(&[I, FLAT_VII, I, FLAT_VII], 25.0),
    share(&[I, IV, I, IV], 25.0),
    share(&[I, VI, IV, V], 15.0),
];

static MAJOR_PRE_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[IV, IV, V, V], 60.0), share(&[FLAT_VII, FLAT_VII, IV, IV], 40.0)];

static MAJOR_CHORUS: [Weighted<ChordLoop>; 3] =
    [share(&[IV, I, V, I], 40.0), share(&[IV, FLAT_VII, I, I], 35.0), share(&[IV, V, I, VI], 25.0)];

static MAJOR_BRIDGE: [Weighted<ChordLoop>; 2] = [
    share(&[FLAT_VII, IV, FLAT_VII, V], 50.0),
    share(&[FLAT_VI, FLAT_VII, FLAT_VI, FLAT_VII], 50.0),
];

/// The retired template's "minor two chord": the home chord and the major chord a whole step under it.
static MINOR_VERSE: [Weighted<ChordLoop>; 1] = [share(&[I, VII, I, VII], 100.0)];

static MINOR_PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, VII, VII], 100.0)];

static MINOR_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[VI, VII, I, I], 100.0)];

static MINOR_BRIDGE: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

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
        85.0,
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
        15.0,
    ),
];

/// The retired template's three forms, with its eight-bar intro and sixteen-bar verse.
static WITH_A_SOLO: [FormSection; 9] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static VERSE_AND_CHORUS: [FormSection; 7] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 8] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] =
    [share(&WITH_A_SOLO, 40.0), share(&VERSE_AND_CHORUS, 35.0), share(&WITH_A_BRIDGE, 25.0)];

static ARCS: [Weighted<Arc>; 2] = [share(Arc::RisingInSteps, 60.0), share(Arc::OneLongClimb, 40.0)];

/// The light drummer: the kick and a side stick alone, then the snare and the hats in eighths, then the tambourine,
/// then the ride.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[P, N, N, N, P, N, N, N],
            backbeat: KitPieceKind::SideStick,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[P, N, S, N, P, N, S, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[(KitPieceKind::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(KitPieceKind::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
    ],
    enters: [1, 4, 6, 9],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

/// The clean guitar: the strings picked a beat apart, then picked up and down the chord, then the template's strum,
/// then down and up on every eighth.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(PICKED_HALVES), Some(ARPEGGIO_UP_DOWN), Some(FOLK_STRUM), Some(DOWN_UP_EIGHTHS)],
    spread: 14,
    loose_timing: 6,
};

/// The bass: the two-feel, root and fifth with a pickup into each next root, once the song moves (catalog 29).
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, Some(AccompanimentStyle::TwoFeel), None, None] };

static PLAYERS: [MemberStyle; 4] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: CLEAN_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        musician: LEAD_GUITARIST,
        player_type: MemberType::LeavesMostOut,
        octave: LEAD_OCTAVE,
        ways: [None, None, None, Some(&ANSWER_AT_THE_END)],
        enters: [1, 3, 6, 7],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Voices,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        musician: BACKUP_SINGERS,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, Some(&TRIAD_HELD), Some(&HIGH_TRIAD_HELD), Some(&VOICES_ANSWER)],
        enters: [4, 5, 6, 8],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_HELD),
            Some(&ROOT_AND_FIFTH),
            Some(&ROOT_FIFTH_TO_OCTAVE),
        ],
        enters: [1, 4, 6, 7],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Weighted<SongKind>; 3] = [
    share(SongKind::VerseAndChorusOnOneLoop, 50.0),
    share(SongKind::VerseWithRefrain, 30.0),
    share(SongKind::ContrastingVerseAndChorus, 20.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Weighted<LinePlan>; 3] = [
    share(LinePlan::TwoPairs, 50.0),
    share(LinePlan::QuestionAndAnswerTwice, 30.0),
    share(LinePlan::HookEveryLine, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 2] =
    [share(LinePlan::VerseTwoPairs, 60.0), share(LinePlan::VerseLineAndAnswer, 40.0)];

pub(crate) static FOLK_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: FOLK_ROCK,
    tempo: TempoLimits { slowest: 108, fastest: 132 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    kinds: WeightedChoices::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: WeightedChoices::new(&CHORUS_PLANS),
    refrain_plans: WeightedChoices::new(&REFRAIN_PLANS),
    verse_plans: WeightedChoices::new(&VERSE_PLANS),
    thread: HookBorrowing::RhythmEcho,
    pre_chorus_tune: Some(&SIXTIES_POP),
    contrast: ContrastStrengths {
        height: Strength::Slight,
        busyness: Strength::Slight,
        long_notes: Strength::Clear,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Rare,
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 3,
        verse: 4,
        pre_chorus: 5,
        chorus: 6,
        bridge: 4,
        solo: 6,
        ending: 5,
        peak: 7,
    },
    arcs: WeightedChoices::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: CLEAN_GUITAR,
};
