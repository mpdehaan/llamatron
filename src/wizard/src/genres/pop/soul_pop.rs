// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Soul pop, as rough presets read from the retired sixties pop template's row: a guitar chopping on two and four, a
//! piano filling out to eighths, horns pushing into three, a saxophone answering and taking the solo, answering
//! voices, a busy melodic bass, the snare on every beat with a tambourine, at 112 to 132 beats a minute, in major
//! keys. The research note (genres/SIXTIES_POP.md) gives a dance backbeat on every beat, a tambourine and a busy
//! melodic bass; every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, I, II, IV, V};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{
    ANSWERING_PLAYER, BACKING_PIANO, BACKUP_SINGERS, BASSIST, HORN_SECTION, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{POP, SOUL_POP};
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
use crate::genres::pop::{
    DOO_WOP_BRIDGE, DOO_WOP_CHORUS, DOO_WOP_VERSE, ONE_AND_FOUR_BRIDGE, ONE_AND_FOUR_CHORUS,
    ONE_AND_FOUR_VERSE, PRE_CHORUS, STEPPING_UP_BRIDGE, STEPPING_UP_CHORUS, STEPPING_UP_VERSE,
    THREE_CHORD_BRIDGE, THREE_CHORD_CHORUS, THREE_CHORD_VERSE,
};
use crate::genres::strokes::{CHOPS_TWO_FOUR, CHOPS_WITH_PICKUP, FOLK_STRUM, ONE_STRUM};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, HORN_ANSWER_LATE, HORN_PUSH_TO_THREE,
    MELODIC_BUSY, MELODIC_BUSY_HIGH, ROOT_AND_FIFTH, ROOT_AND_FIFTH_SPACED, TRIAD_HALVES,
    TRIAD_HELD, TRIAD_QUARTERS, VOICES_ANSWER,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::SIXTIES_POP;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const CLEAN_GUITAR: i64 = 28;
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

/// The retired template's "one and four", "doo-wop", "three chord", "one and two" and "stepping up".
static VERSE: [Share<ChordLoop>; 5] = [
    share(ONE_AND_FOUR_VERSE, 25.0),
    share(DOO_WOP_VERSE, 20.0),
    share(THREE_CHORD_VERSE, 20.0),
    share(&[I, II, I, II], 20.0),
    share(STEPPING_UP_VERSE, 15.0),
];

static CHORUS: [Share<ChordLoop>; 5] = [
    share(ONE_AND_FOUR_CHORUS, 25.0),
    share(DOO_WOP_CHORUS, 20.0),
    share(THREE_CHORD_CHORUS, 20.0),
    share(&[IV, V, I, I], 20.0),
    share(STEPPING_UP_CHORUS, 15.0),
];

static BRIDGE: [Share<ChordLoop>; 5] = [
    share(ONE_AND_FOUR_BRIDGE, 25.0),
    share(DOO_WOP_BRIDGE, 20.0),
    share(THREE_CHORD_BRIDGE, 20.0),
    share(&[IV, V, IV, V], 20.0),
    share(STEPPING_UP_BRIDGE, 15.0),
];

static HARMONY: [Share<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: Shares::new(&VERSE),
        pre_chorus: Shares::new(&PRE_CHORUS),
        chorus: Shares::new(&CHORUS),
        bridge: Shares::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's forms, with its sixteen-bar verse.
static WITH_A_BREAK: [FormSection; 10] = [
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
    share(&WITH_A_BREAK, 50.0),
    share(&WITH_A_BRIDGE, 30.0),
    share(&SHORT, 20.0),
];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::RisingInSteps, 60.0),
    share(Arc::LoudChoruses, 40.0),
];

/// The drummer: the snare on two and four with the hats in quarters, then the template's snare on every beat with
/// the hats in eighths, then the tambourine on two and four, then the handclaps with it.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[S, N, L, N, S, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[S, N, L, N, S, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(Drum::Tambourine, &[P, N, L, N, P, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[S, N, L, N, S, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[
                (Drum::Tambourine, &[P, N, L, N, P, N, L, N]),
                (Drum::Clap, &[N, N, L, N, N, N, L, N]),
            ],
        },
    ],
    enters: [1, 4, 7, 10],
    feel: DrumFeel::SnareBehind,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

/// The guitarist: one chord rung, then the template's chops on two and four, then chops with a pickup, then the
/// strum. The retired sixties rhythm player's second level.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some(ONE_STRUM),
        Some(CHOPS_TWO_FOUR),
        Some(CHOPS_WITH_PICKUP),
        Some(FOLK_STRUM),
    ],
    spread: 12,
    loose_timing: 6,
};

/// The piano: a chord held, then half-note chords as written, then short beat chords, then hammered eighths; right-hand
/// figures only, since the busy bassist carries the roots (catalog: sixties pop, 13 and block chords).
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::HammeredEighths),
    ],
};

static PLAYERS: [PlayerStyle; 6] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: CLEAN_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: PlayerType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: Accompaniment::Guitar(&GUITAR),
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
            Some(&TRIAD_HALVES),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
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
        enters: [5, 5, 7, 9],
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
        enters: [1, 4, 6, 9],
        accompaniment: Accompaniment::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::ContrastingVerseAndChorus, 60.0),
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
    share(LinePlan::VerseWithRefrain, 60.0),
    share(LinePlan::LineRefrainLineRefrain, 40.0),
];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static SOUL_POP_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: SOUL_POP,
    tempo: TempoBand {
        slowest: 112,
        fastest: 132,
    },
    keys: Shares::new(&PIANO_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockHookExpectedRest,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::RhythmEcho,
    pre_chorus_tune: Some(&SIXTIES_POP),
    contrast: ContrastStrengths {
        height: Strength::Clear,
        busyness: Strength::Slight,
        long_notes: Strength::Slight,
        band: Strength::Clear,
    },
    pre_chorus_share: PreChorusShare::Sometimes,
    grid: Grid::Eighths,
    key_change: KeyChange::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Pop,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 4,
        verse: 4,
        pre_chorus: 5,
        chorus: 7,
        bridge: 5,
        solo: 6,
        ending: 6,
        peak: 8,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
