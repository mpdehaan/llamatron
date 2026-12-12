// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! New wave, as rough presets read from the retired rock template's row: a clean guitar clipping the offbeats, an
//! organ holding the chords once the song lifts, the kick on every beat with handclaps, roots in eighths on the bass
//! and an organ solo, at 132 to 156 beats a minute, in major keys three songs in five and minor keys the rest. The
//! research note (genres/ROCK.md) gives drums and bass or keys first, tight and dry, an eighth-note bass and synth
//! hooks; every state and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::constants::generators::{
    BACKING_ORGAN, BASSIST, LEAD_ORGAN, RHYTHM_GUITARIST,
};
use llamatron_model::schema::tables::constants::genres::{NEW_WAVE, ROCK};
use llamatron_music_theory::numeral::{KeyScale, FLAT_VI, FLAT_VII, I, II, III, IV, V, VI, VII};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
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
use crate::genres::strokes::{OFFBEAT_STABS, OFFBEAT_UPS, OFFBEAT_UPS_HALF, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, HIGH_TRIAD_HELD, LITTLE_RUN_UP, ROOT_HELD, ROOT_QUARTERS,
    ROOT_WITH_THE_KICK, TRIAD_HELD,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::RIFF_ROCK;
use crate::riff::{RiffKind, RiffStyle};
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::HookBorrowing;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const CLEAN_GUITAR: i64 = 28;
const ORGAN: i64 = 19;
const FINGERED_BASS: i64 = 34;
const SQUARE_LEAD: i64 = 81;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 4;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "four chord", "one and two" and "flat seven vamp".
static MAJOR_VERSE: [Weighted<ChordLoop>; 3] = [
    share(&[I, VI, IV, V], 40.0),
    share(&[I, II, I, II], 25.0),
    share(&[I, FLAT_VII, I, FLAT_VII], 35.0),
];

static MAJOR_PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static MAJOR_CHORUS: [Weighted<ChordLoop>; 3] =
    [share(&[IV, V, I, VI], 40.0), share(&[IV, V, I, I], 25.0), share(&[IV, FLAT_VII, I, I], 35.0)];

static MAJOR_BRIDGE: [Weighted<ChordLoop>; 3] = [
    share(&[IV, IV, V, V], 40.0),
    share(&[IV, V, IV, V], 25.0),
    share(&[FLAT_VI, FLAT_VII, FLAT_VI, FLAT_VII], 35.0),
];

/// The retired template's "minor anthem" and "minor two chord".
static MINOR_VERSE: [Weighted<ChordLoop>; 2] =
    [share(&[I, VI, III, VII], 50.0), share(&[I, VII, I, VII], 50.0)];

static MINOR_PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, VI, VII, VII], 100.0)];

static MINOR_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[VI, III, VII, I], 50.0), share(&[VI, VII, I, I], 50.0)];

static MINOR_BRIDGE: [Weighted<ChordLoop>; 2] =
    [share(&[IV, VI, VII, VII], 50.0), share(&[IV, IV, V, V], 50.0)];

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
        60.0,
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
        40.0,
    ),
];

/// The retired template's forms, with its eight-bar intro and sixteen-bar verse.
static WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 10] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Solo, 8),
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

static PRE_CHORUS_AND_A_BRIDGE: [FormSection; 11] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&WITH_A_BRIDGE_AND_A_SOLO, 40.0),
    share(&WITH_A_BRIDGE, 30.0),
    share(&PRE_CHORUS_AND_A_BRIDGE, 30.0),
];

static ARCS: [Weighted<Arc>; 2] =
    [share(Arc::RisingInSteps, 60.0), share(Arc::PlayerEachSection, 40.0)];

/// The tight drummer: the kick on one and three with the hats in quarters, then the template's kick on every beat
/// with the hats in eighths, then the handclaps on two and four, then the hats opening on every and.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(KitPieceKind::Clap, &[N, N, L, N, N, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[N, L, N, P, N, L, N, P],
            others: &[(KitPieceKind::Clap, &[N, N, L, N, N, N, L, N])],
        },
    ],
    enters: [1, 4, 6, 9],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The clean guitar: chords on the beat, then up on the ands of two and four, then the template's clipped offbeats,
/// then short stabs on every and.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(QUARTER_DOWNS), Some(OFFBEAT_UPS_HALF), Some(OFFBEAT_UPS), Some(OFFBEAT_STABS)],
    spread: 4,
    loose_timing: 0,
};

/// The organ: a pad held while light, then short beat chords, then the reed-tone eighths as hammered eighths, then the
/// chord an octave up held (catalog 114).
static ORGAN_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::HammeredEighths),
        None,
    ],
};

/// The bass: pumping eighths into each next root, then the octave bass at the fullest (catalog 30, 34).
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        None,
        Some(AccompanimentStyle::PumpingEighths),
        Some(AccompanimentStyle::OctaveBass),
    ],
};

static PLAYERS: [MemberStyle; 4] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: CLEAN_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Busy,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        job: Job::Color,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ORGAN,
        musician: BACKING_ORGAN,
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&HIGH_TRIAD_HELD)],
        enters: [5, 6, 8, 10],
        accompaniment: BarRouting::KeysBand(&ORGAN_FIGURES),
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: ORGAN,
        musician: LEAD_ORGAN,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&LITTLE_RUN_UP)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        ways: [Some(&ROOT_QUARTERS), Some(&ROOT_WITH_THE_KICK), Some(&ROOT_HELD), Some(&ROOT_HELD)],
        enters: [1, 4, 7, 10],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Weighted<SongKind>; 2] = [
    share(SongKind::VerseAndChorusOnOneLoop, 60.0),
    share(SongKind::ContrastingVerseAndChorus, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Weighted<LinePlan>; 3] = [
    share(LinePlan::HookEveryLine, 50.0),
    share(LinePlan::QuestionAndAnswerTwice, 30.0),
    share(LinePlan::Chant, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 2] =
    [share(LinePlan::VerseLineAndAnswer, 60.0), share(LinePlan::VerseOneLineTurning, 40.0)];

pub(crate) static NEW_WAVE_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: NEW_WAVE,
    tempo: TempoLimits { slowest: 132, fastest: 156 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    kinds: WeightedChoices::new(&KINDS),
    chorus_writer: ChorusWriter::StockHookExpectedRest,
    chorus_plans: WeightedChoices::new(&CHORUS_PLANS),
    refrain_plans: WeightedChoices::new(&REFRAIN_PLANS),
    verse_plans: WeightedChoices::new(&VERSE_PLANS),
    thread: HookBorrowing::OppositeShape,
    pre_chorus_tune: Some(&RIFF_ROCK),
    contrast: ContrastStrengths {
        height: Strength::Clear,
        busyness: Strength::Slight,
        long_notes: Strength::Slight,
        band: Strength::Strong,
    },
    pre_chorus_share: PreChorusShare::Sometimes,
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: Some(RiffStyle { job: Job::Color, kind: RiffKind::KeyboardFigure }),
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 5,
        pre_chorus: 6,
        chorus: 7,
        bridge: 5,
        solo: 7,
        ending: 7,
        peak: 8,
    },
    arcs: WeightedChoices::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: SQUARE_LEAD,
};
