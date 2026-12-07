// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Jump blues, as rough presets read from the retired blues template's row: twelve-bar choruses with the six, two and
//! five leading home, horns riffing behind the singer, a saxophone answering and taking the solos in pairs, a walking
//! bass, the drums on a swing ride, at 160 to 180 beats a minute, in major keys. The research note (genres/BLUES.md)
//! gives fast, swung, horns riffing behind the singer. The band and the drums play on triplets, swung; the
//! turnaround's two chords a bar are not written yet. Every state and share is judgment.

use llamatron_music_theory::numeral::KeyScale;
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{ANSWERING_PLAYER, BASSIST, HORN_SECTION};
use llamatron_names::genre_names::{BLUES, JUMP_BLUES};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
};

use crate::band::{hit, Accompaniment, Job, KeysBandStyle, PlayerStyle, PlayerType, Tone, Way};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::blues::{APPROACH, BRIDGE, PRE_CHORUS, QUICK_CHANGE, TWO_FIVE};
use crate::genres::keys::HORN_KEYS;
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_FALLING, ANSWER_RISING, BOOGIE_UP_AND_BACK, DOTTED_QUARTER, EIGHTH,
    HORN_ANSWER_LATE, HORN_PUSH_TO_THREE, ONE_AND, ROOT_HELD, TRIAD_HELD, TWO, WALKING_DOWN,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{Touch, L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const UPRIGHT_BASS: i64 = 33;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

/// The horns' riff: a short chord on the and of one pushing into a longer one on two, the retired template's "horn
/// riffs" with its twelve eighths a bar written as eight.
static HORN_RIFF: Way = Way {
    hits: &[
        hit(ONE_AND, EIGHTH, Tone::Triad, Touch::Accent),
        hit(TWO, DOTTED_QUARTER, Tone::Triad, Touch::Plain),
    ],
};

static CHORUSES: [Share<ChordLoop>; 2] = [share(TWO_FIVE, 65.0), share(QUICK_CHANGE, 35.0)];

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
static TWO_PAIRS_OF_SOLOS: [FormSection; 11] = [
    section(Part::Intro, 4),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Ending, 2),
];

static TWO_SOLOS_TOGETHER: [FormSection; 8] = [
    section(Part::Intro, 4),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 2] = [
    share(&TWO_PAIRS_OF_SOLOS, 55.0),
    share(&TWO_SOLOS_TOGETHER, 45.0),
];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::RisingInSteps, 60.0),
    share(Arc::LoudChoruses, 40.0),
];

/// The drummer: the template's swing ride over a feathered kick, then the snare on two and four, then the snare
/// harder with the kick firm, then the hats half open in place of the ride.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[P, N, S, N, P, N, S, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, S, N, N, N, S, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, N, L, S, L, N, L, S],
            others: &[],
        },
        DrumBar {
            kick: &[P, N, S, N, P, N, S, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, N, L, S, L, N, L, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, S, L, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, N, L, P, L, N, L, P],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, S, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, N, L, P, L, N, L, P],
            others: &[],
        },
    ],
    enters: [1, 4, 6, 8],
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The bass: the two-feel while light, then a walking line into each next root, then the walk down and the boogie as
/// written (catalog: walking, 29).
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        Some(AccompanimentStyle::TwoFeel),
        Some(AccompanimentStyle::WalkingBass),
        None,
        None,
    ],
};

static PLAYERS: [PlayerStyle; 3] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        musician: HORN_SECTION,
        player_type: PlayerType::Anchors,
        octave: HORNS_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&HORN_RIFF),
            Some(&HORN_ANSWER_LATE),
            Some(&HORN_PUSH_TO_THREE),
        ],
        enters: [1, 4, 6, 8],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        musician: ANSWERING_PLAYER,
        player_type: PlayerType::ShowsOff,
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
        sound: UPRIGHT_BASS,
        musician: BASSIST,
        player_type: PlayerType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_HELD),
            Some(&WALKING_DOWN),
            Some(&BOOGIE_UP_AND_BACK),
        ],
        enters: [1, 4, 6, 9],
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
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 2] = [
    share(TwelveBarForm::RiffChorus, 60.0),
    share(TwelveBarForm::StopTimeRefrain, 40.0),
];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static JUMP_BLUES_PRESETS: Subgenre = Subgenre {
    genre: BLUES,
    name: JUMP_BLUES,
    tempo: TempoBand {
        slowest: 160,
        fastest: 180,
    },
    keys: Shares::new(&HORN_KEYS),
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
        intro: 5,
        verse: 5,
        pre_chorus: 5,
        chorus: 5,
        bridge: 5,
        solo: 6,
        ending: 8,
        peak: 9,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
