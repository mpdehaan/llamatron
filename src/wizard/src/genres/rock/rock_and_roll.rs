// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rock and roll, as rough presets read from the retired rock template's row: twelve-bar choruses, a walking boogie
//! on the bass, a piano pounding eighths, an overdriven guitar chugging on power chords, the ride in eighths and a
//! saxophone answering and taking the solo, at 150 to 180 beats a minute, in major keys. The research note
//! (genres/ROCK.md) gives twelve-bar or three-chord songs, fast, a shuffle or straight eighths, a fill in and a hard
//! stop. A twelve-bar section is a chorus, as blues players count one time through the twelve bars; the shuffle and
//! the boogie guitar's sixth are not written yet. Every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, I, IV, V};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{
    ANSWERING_PLAYER, BACKING_PIANO, BASSIST, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{ROCK, ROCK_AND_ROLL};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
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
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::strokes::{BOOGIE_CHUG, EIGHTH_DOWNS, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, BOOGIE_UP_AND_BACK, BOOGIE_WALK, HIGH_TRIAD_EIGHTHS,
    POWER_RINGING, ROOT_HELD, ROOT_WITH_THE_KICK, TRIAD_HALVES, TRIAD_HELD,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const OVERDRIVEN_GUITAR: i64 = 30;
const PIANO: i64 = 1;
const SAXOPHONE: i64 = 67;
const FINGERED_BASS: i64 = 34;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const PIANO_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

/// The twelve bars, the turn back to the five chord in the last bar.
const TWELVE_BAR: ChordLoop = &[I, I, I, I, IV, IV, I, I, V, IV, I, V];

/// The retired template's "twelve bar", "three chord", "one and four" and "four to one".
static VERSE: [Share<ChordLoop>; 4] = [
    share(TWELVE_BAR, 55.0),
    share(&[I, IV, I, V], 25.0),
    share(&[I, IV, I, IV], 10.0),
    share(&[IV, I, V, I], 10.0),
];

static PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static CHORUS: [Share<ChordLoop>; 2] = [share(TWELVE_BAR, 65.0), share(&[I, IV, I, V], 35.0)];

static BRIDGE: [Share<ChordLoop>; 2] = [
    share(&[IV, IV, I, I, IV, IV, V, V], 60.0),
    share(&[IV, I, IV, V], 40.0),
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

/// The retired template's forms, each twelve-bar verse written as a twelve-bar chorus and each solo twelve bars.
static CHORUSES_IN_A_ROW: [FormSection; 8] = [
    section(Part::Intro, 4),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 9] = [
    section(Part::Intro, 4),
    section(Part::Chorus, 12),
    section(Part::Chorus, 12),
    section(Part::Bridge, 8),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Bridge, 8),
    section(Part::Chorus, 12),
    section(Part::Ending, 2),
];

static WITH_A_VERSE: [FormSection; 8] = [
    section(Part::Intro, 4),
    section(Part::Verse, 12),
    section(Part::Chorus, 12),
    section(Part::Verse, 12),
    section(Part::Chorus, 12),
    section(Part::Solo, 12),
    section(Part::Chorus, 12),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&CHORUSES_IN_A_ROW, 45.0),
    share(&WITH_A_BRIDGE, 30.0),
    share(&WITH_A_VERSE, 25.0),
];

static ARCS: [Share<Arc>; 2] = [share(Arc::RisingInSteps, 60.0), share(Arc::Level, 40.0)];

/// The drummer: the hats in quarters, then the ride in eighths over a soft kick on every beat with the hat pedal
/// closing on two and four (the drumming styles' early rock and roll), then the hats half open, then the ride with
/// the snare on every beat.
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
            kick: &[S, N, S, N, S, N, S, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(Drum::PedalHat, &[N, N, P, N, N, N, P, N])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[S, N, L, N, S, N, L, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, P, L, P, L, P, L, P],
            others: &[],
        },
    ],
    enters: [1, 4, 7, 9],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist over held power chords: half-note strums, then downstrokes on the beat, then the shuffle's chug,
/// then downstrokes on every eighth.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some(HALF_STRUMS),
        Some(QUARTER_DOWNS),
        Some(BOOGIE_CHUG),
        Some(EIGHTH_DOWNS),
    ],
    spread: 14,
    loose_timing: 6,
};

/// The piano: half-note chords as written while light, then short beat chords on the beats, then hammered eighths, then
/// the hammered chord an octave up as written (catalog 13).
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::HammeredEighths),
        None,
    ],
};

/// The bass: the two-feel of early rock and roll while light, root and fifth with a pickup into the next root
/// (catalog 29); the boogie lines as written above it.
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [Some(AccompanimentStyle::TwoFeel), None, None, None],
};

static PLAYERS: [PlayerStyle; 4] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: OVERDRIVEN_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: PlayerType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: Accompaniment::Guitar(&GUITAR),
    },
    PlayerStyle {
        job: Job::Color,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        musician: BACKING_PIANO,
        player_type: PlayerType::Busy,
        octave: PIANO_OCTAVE,
        ways: [
            Some(&TRIAD_HALVES),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&HIGH_TRIAD_EIGHTHS),
        ],
        enters: [1, 6, 8, 10],
        accompaniment: Accompaniment::KeysBand(&PIANO_FIGURES),
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        musician: ANSWERING_PLAYER,
        player_type: PlayerType::ShowsOff,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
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
            Some(&ROOT_WITH_THE_KICK),
            Some(&BOOGIE_WALK),
            Some(&BOOGIE_UP_AND_BACK),
        ],
        enters: [1, 5, 7, 9],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::TwelveBar, 60.0),
    share(SongKind::VerseWithRefrain, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 1] =
    [share(LinePlan::StatementRestatementDepartureReturn, 100.0)];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 2] = [
    share(TwelveBarForm::SungLines, 60.0),
    share(TwelveBarForm::StopTimeRefrain, 40.0),
];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static ROCK_AND_ROLL_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ROCK_AND_ROLL,
    tempo: TempoBand {
        slowest: 150,
        fastest: 180,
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
    grid: Grid::Sixteenths,
    key_change: KeyChange::Never,
    swing: Swing::Eighths(56),
    solo: SoloStyle::Rock,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 6,
        verse: 7,
        pre_chorus: 7,
        chorus: 7,
        bridge: 7,
        solo: 9,
        ending: 8,
        peak: 9,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: OVERDRIVEN_GUITAR,
};
