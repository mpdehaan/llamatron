// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sixties soul, as rough presets read from the retired soul and funk template's row: a guitar chopping on two and
//! four, a piano filling out to eighths, horns answering the singer, a saxophone taking the solo, answering voices, a
//! busy melodic bass, the snare on every beat with a tambourine, at 112 to 128 beats a minute, in major keys on the
//! two-chord vamp. The research note (genres/SOUL_FUNK.md, "Sixties Soul, More") gives a steady backbeat, horns
//! answering, a busy melodic bass, a snare or tambourine on every beat and I IV as the leading loop; the
//! template's sixteenths are folded onto eighths. Every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{
    ANSWERING_PLAYER, BACKING_PIANO, BACKUP_SINGERS, BASSIST, HORN_SECTION, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{FUNK_GENRE, SIXTIES_SOUL};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_PIANO_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{Accompaniment, GuitarStyle, Job, KeysBandStyle, PlayerStyle, PlayerType};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::soul_funk::{
    DOO_WOP, DOO_WOP_BRIDGE, PRE_CHORUS, STEPPING_UP, STEPPING_UP_BRIDGE, THREE_CHORD,
    THREE_CHORD_BRIDGE, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::genres::strokes::{CHOPS_TWO_FOUR, CHOPS_WITH_PICKUP, FOLK_STRUM, ONE_STRUM};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, HORN_ANSWER_LATE, HORN_PUSH_TO_THREE,
    MELODIC_BUSY, MELODIC_BUSY_HIGH, ROOT_AND_FIFTH, ROOT_AND_FIFTH_SPACED, TRIAD_EIGHTHS,
    TRIAD_HELD, TRIAD_QUARTERS, VOICES_ANSWER,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::FUNK_AND_SOUL;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::Thread;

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

static VERSE: [Share<ChordLoop>; 4] = [
    share(TWO_CHORD_VAMP, 30.0),
    share(THREE_CHORD, 25.0),
    share(DOO_WOP, 25.0),
    share(STEPPING_UP, 20.0),
];

static BRIDGE: [Share<ChordLoop>; 4] = [
    share(TWO_CHORD_BRIDGE, 30.0),
    share(THREE_CHORD_BRIDGE, 25.0),
    share(DOO_WOP_BRIDGE, 25.0),
    share(STEPPING_UP_BRIDGE, 20.0),
];

static HARMONY: [Share<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: Shares::new(&VERSE),
        pre_chorus: Shares::new(&PRE_CHORUS),
        chorus: Shares::new(&VERSE),
        bridge: Shares::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's forms, with its sixteen-bar verse.
static WITH_A_SOLO: [FormSection; 10] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Solo, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 9] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static SHORT: [FormSection; 7] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&WITH_A_SOLO, 50.0),
    share(&WITH_A_BRIDGE, 30.0),
    share(&SHORT, 20.0),
];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::RisingInSteps, 60.0),
    share(Arc::LoudChoruses, 40.0),
];

/// The drummer: a plain backbeat with the hats in quarters, then the plain backbeat with the hats in eighths, then the
/// template's snare on every beat with the tambourine on two and four, then the tambourine on every eighth (the
/// drumming research, corrected: the plain backbeat at least as common as the snare on every beat).
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[S, N, L, N, S, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(Drum::Tambourine, &[P, N, L, N, P, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[S, N, L, N, S, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(Drum::Tambourine, &[S, S, L, S, S, S, L, S])],
        },
    ],
    enters: [1, 4, 6, 9],
    feel: DrumFeel::SnareBehind,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

/// The guitarist: one chord rung, then the template's chops on two and four, then chops with a pickup, then the
/// strum. The retired soul rhythm player's second level.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [
        Some(ONE_STRUM),
        Some(CHOPS_TWO_FOUR),
        Some(CHOPS_WITH_PICKUP),
        Some(FOLK_STRUM),
    ],
    spread: 12,
    loose_timing: 8,
};

/// The piano: a chord held while light, then short beat chords, then quarter-note chords over the low root on one and
/// three, then the chord in eighths as written (catalog: soul, 12).
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::QuarterNoteChords),
        None,
    ],
};

static PLAYERS: [PlayerStyle; 6] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: PlayerType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
        ],
        enters: [1, 4, 7, 10],
        accompaniment: Accompaniment::Guitar(&GUITAR_STROKES),
    },
    PlayerStyle {
        job: Job::Color,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        musician: BACKING_PIANO,
        player_type: PlayerType::Anchors,
        octave: PIANO_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_EIGHTHS),
        ],
        enters: [1, 5, 7, 9],
        accompaniment: Accompaniment::KeysBand(&PIANO_FIGURES),
    },
    PlayerStyle {
        job: Job::Color,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        musician: HORN_SECTION,
        player_type: PlayerType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&HORN_PUSH_TO_THREE),
            Some(&HORN_ANSWER_LATE),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [6, 6, 7, 9],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        musician: ANSWERING_PLAYER,
        player_type: PlayerType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Voices,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        musician: BACKUP_SINGERS,
        player_type: PlayerType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [
            None,
            Some(&VOICES_ANSWER),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [6, 6, 7, 9],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: PlayerType::Busy,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_AND_FIFTH_SPACED),
            Some(&ROOT_AND_FIFTH),
            Some(&MELODIC_BUSY),
            Some(&MELODIC_BUSY_HIGH),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: Accompaniment::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::VerseAndChorusOnOneLoop, 60.0),
    share(SongKind::VerseWithRefrain, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 3] = [
    share(LinePlan::QuestionAndAnswerTwice, 50.0),
    share(LinePlan::Chant, 30.0),
    share(LinePlan::HookEveryLine, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 2] = [
    share(LinePlan::LineRefrainLineRefrain, 60.0),
    share(LinePlan::VerseWithRefrain, 40.0),
];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static SIXTIES_SOUL_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: SIXTIES_SOUL,
    tempo: TempoBand {
        slowest: 112,
        fastest: 128,
    },
    keys: Shares::new(&PIANO_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::SameFigureThinner,
    pre_chorus_tune: Some(&FUNK_AND_SOUL),
    contrast: ContrastStrengths {
        height: Strength::Clear,
        busyness: Strength::Slight,
        long_notes: Strength::Slight,
        band: Strength::Clear,
    },
    pre_chorus_share: PreChorusShare::Sometimes,
    grid: Grid::Eighths,
    key_change: KeyChange::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Soul,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 5,
        verse: 5,
        pre_chorus: 6,
        chorus: 7,
        bridge: 6,
        solo: 7,
        ending: 7,
        peak: 9,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
