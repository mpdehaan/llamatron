// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Slow blues, as rough presets read from the retired blues template's row: twelve-bar choruses, a piano striking the
//! chords on every eighth, a lead guitar answering and taking the solos, the bass walking slowly, the drums moving to
//! the ride with a rim click, at 54 to 70 beats a minute, in major keys. The research note (genres/BLUES.md) gives
//! twelve-eight time, room for long answers and the drums on the ride with soft ghost notes. The band and the drums
//! play on triplets, the template's eighths placed long and short; the riding cymbal plays three to a beat. Every
//! state and share is judgment.

use llamatron_music_theory::numeral::KeyScale;
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{BACKING_PIANO, BASSIST, LEAD_GUITARIST};
use llamatron_names::genre_names::{BLUES, SLOW_BLUES};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
};

use crate::band::{Accompaniment, Job, KeysBandStyle, PlayerStyle, PlayerType};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::blues::{APPROACH, BRIDGE, PRE_CHORUS, SLOW_CHANGE, TWELVE_BAR};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_FALLING, ANSWER_RISING, HIGH_TRIAD_EIGHTHS, ROOT_AND_FIFTH_HALVES,
    ROOT_HELD, SLOW_WALK, TRIAD_EIGHTHS, TRIAD_HELD,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{G, L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const PIANO: i64 = 1;
const LEAD_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const PIANO_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

static CHORUSES: [Share<ChordLoop>; 2] = [share(SLOW_CHANGE, 65.0), share(TWELVE_BAR, 35.0)];

static HARMONY: [Share<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: Shares::new(&CHORUSES),
        pre_chorus: Shares::new(&PRE_CHORUS),
        chorus: Shares::new(&CHORUSES),
        bridge: Shares::new(&BRIDGE),
        approach: APPROACH,
    },
    100.0,
)];

/// The retired template's forms, every chorus and solo twelve bars.
static ONE_SOLO: [FormSection; 6] = [
    section(Part::Intro, 4),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Ending, 2),
];

static TWO_SOLOS_TOGETHER: [FormSection; 7] = [
    section(Part::Intro, 4),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 2] = [share(&ONE_SOLO, 50.0), share(&TWO_SOLOS_TOGETHER, 50.0)];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::OneLongClimb, 55.0),
    share(Arc::RisingInSteps, 45.0),
];

/// The drummer: the template's slow and sparse bar, then its slow twelve-eight with the hats three to a beat on the
/// triplets (WIZ-26.18), then the ride three to a beat with a rim click and ghost notes, then the ride with the snare
/// struck.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, N, P, N, P, N, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, N, N, S],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, S, P, S, S, L, S, S, P, S, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, G, L, N, N, G, L, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, S, S, P, S, S, L, S, S, P, S, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, S],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, G, L, N, N, G, L, G],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, P, P, L, P, P, L, P, P, L, P, P],
            others: &[],
        },
    ],
    enters: [1, 3, 5, 8],
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The piano: a chord held while light, then quarter-note chords over the low root on one and three (catalog 12),
/// then the chords in eighths as written.
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::QuarterNoteChords),
        None,
        None,
    ],
};

/// The bass: the slow walk as written, then a walking line into each next root at the fullest.
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, None, None, Some(AccompanimentStyle::WalkingBass)],
};

static PLAYERS: [PlayerStyle; 3] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        musician: BACKING_PIANO,
        player_type: PlayerType::Anchors,
        octave: PIANO_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_EIGHTHS),
            Some(&HIGH_TRIAD_EIGHTHS),
        ],
        enters: [1, 3, 5, 8],
        accompaniment: Accompaniment::KeysBand(&PIANO_FIGURES),
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        musician: LEAD_GUITARIST,
        player_type: PlayerType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [
            None,
            Some(&ANSWER_AT_THE_END),
            Some(&ANSWER_FALLING),
            Some(&ANSWER_RISING),
        ],
        enters: [1, 3, 6, 9],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: PlayerType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_AND_FIFTH_HALVES),
            Some(&SLOW_WALK),
            Some(&ROOT_HELD),
        ],
        enters: [1, 3, 5, 8],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 1] = [share(SongKind::TwelveBar, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 1] =
    [share(LinePlan::StatementRestatementDepartureReturn, 100.0)];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static SLOW_BLUES_PRESETS: Subgenre = Subgenre {
    genre: BLUES,
    name: SLOW_BLUES,
    tempo: TempoBand {
        slowest: 54,
        fastest: 70,
    },
    keys: Shares::new(&GUITAR_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::SameFigureThinner,
    pre_chorus_tune: None,
    contrast: ContrastStrengths {
        height: Strength::None,
        busyness: Strength::None,
        long_notes: Strength::None,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: Grid::Triplets,
    key_change: KeyChange::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Blues,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 3,
        verse: 3,
        pre_chorus: 4,
        chorus: 3,
        bridge: 4,
        solo: 5,
        ending: 7,
        peak: 9,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
