// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Hard rock, as rough presets read from the retired rock template's row: distorted power chords struck on one and
//! pushed on the and of two, then driven in eighths, half-open hats in quarters, the kick on one and the ands of two
//! and four, roots in eighths on the bass and a guitar solo, at 112 to 140 beats a minute, mostly in minor keys on the
//! riff's chords. The research note (genres/ROCK.md) gives the riff first, a heavy backbeat, big fills and a big
//! finish; the riff itself is not written yet. Every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, FLAT_III, FLAT_VII, I, IV, V, VI, VII};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{BASSIST, LEAD_GUITARIST, RHYTHM_GUITARIST};
use llamatron_names::genre_names::{HARD_ROCK, ROCK};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK,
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
use crate::genres::strokes::{EIGHTH_DOWNS, HELD_PUSH, ONE_STRUM, PALM_MUTED};
use crate::genres::ways::{
    ANSWER_FALLING, ANSWER_RISING, POWER_RINGING, ROOT_EIGHTHS_TO_OCTAVE, ROOT_HELD,
    ROOT_WITH_THE_KICK,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::RIFF_ROCK;
use crate::riff::{RiffKind, RiffStyle};
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const DISTORTION_GUITAR: i64 = 31;
const OVERDRIVEN_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "borrowed flat seven" and "flat three climb", in a major key.
static MAJOR_VERSE: [Share<ChordLoop>; 2] = [
    share(&[I, FLAT_VII, IV, I], 50.0),
    share(&[I, FLAT_III, IV, I], 50.0),
];

static MAJOR_PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[IV, IV, FLAT_VII, FLAT_VII], 100.0)];

static MAJOR_CHORUS: [Share<ChordLoop>; 2] = [
    share(&[IV, I, V, I], 50.0),
    share(&[I, FLAT_VII, IV, IV], 50.0),
];

static MAJOR_BRIDGE: [Share<ChordLoop>; 2] = [
    share(&[FLAT_VII, IV, FLAT_VII, V], 50.0),
    share(&[V, IV, V, IV], 50.0),
];

/// The retired template's "riff on one", eight bars on the home chord before the turn, and its "minor fall".
static MINOR_VERSE: [Share<ChordLoop>; 2] = [
    share(&[I, I, I, I, VI, VII, I, I], 60.0),
    share(&[I, VII, VI, VII], 40.0),
];

static MINOR_PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[VI, VI, VII, VII], 100.0)];

static MINOR_CHORUS: [Share<ChordLoop>; 2] =
    [share(&[I, VI, VII, I], 60.0), share(&[VI, VII, I, I], 40.0)];

static MINOR_BRIDGE: [Share<ChordLoop>; 1] = [share(&[IV, IV, VI, VII], 100.0)];

static HARMONY: [Share<ScaleHarmony>; 2] = [
    share(
        ScaleHarmony {
            scale: KeyScale::Minor,
            verse: Shares::new(&MINOR_VERSE),
            pre_chorus: Shares::new(&MINOR_PRE_CHORUS),
            chorus: Shares::new(&MINOR_CHORUS),
            bridge: Shares::new(&MINOR_BRIDGE),
            approach: VII,
        },
        55.0,
    ),
    share(
        ScaleHarmony {
            scale: KeyScale::Major,
            verse: Shares::new(&MAJOR_VERSE),
            pre_chorus: Shares::new(&MAJOR_PRE_CHORUS),
            chorus: Shares::new(&MAJOR_CHORUS),
            bridge: Shares::new(&MAJOR_BRIDGE),
            approach: V,
        },
        45.0,
    ),
];

/// The retired template's forms, with its sixteen-bar verse and solo.
static WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 10] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Solo, 16),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static WITH_A_SOLO: [FormSection; 8] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Solo, 16),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static LONG_WITH_TWO_SOLOS: [FormSection; 10] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Solo, 16),
    section(Part::Bridge, 8),
    section(Part::Solo, 16),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&WITH_A_BRIDGE_AND_A_SOLO, 45.0),
    share(&WITH_A_SOLO, 40.0),
    share(&LONG_WITH_TWO_SOLOS, 15.0),
];

static ARCS: [Share<Arc>; 2] = [share(Arc::RisingInSteps, 65.0), share(Arc::BigStart, 35.0)];

/// The heavy drummer: the closed hats in quarters, then the template's half-open hats in quarters and its kick, then
/// the hats half open in eighths, then the ride with the kick pushing more.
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
            kick: &[L, N, N, L, N, N, N, L],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, N, N, N, L],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, L],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
    ],
    enters: [1, 4, 7, 9],
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist over held power chords: one chord rung, then the template's chord struck and pushed, then
/// palm-muted eighths, then open downstrokes on every eighth. The retired rock rhythm player's first level: tight.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some(ONE_STRUM),
        Some(HELD_PUSH),
        Some(PALM_MUTED),
        Some(EIGHTH_DOWNS),
    ],
    spread: 4,
    loose_timing: 0,
};

/// The bass: pumping eighths that lead into each next root once the song is strong (catalog 30).
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, None, Some(AccompanimentStyle::PumpingEighths), None],
};

static PLAYERS: [PlayerStyle; 3] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: DISTORTION_GUITAR,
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
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: OVERDRIVEN_GUITAR,
        musician: LEAD_GUITARIST,
        player_type: PlayerType::ShowsOff,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_FALLING), Some(&ANSWER_RISING)],
        enters: [1, 3, 7, 9],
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
            Some(&ROOT_HELD),
            Some(&ROOT_EIGHTHS_TO_OCTAVE),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::VerseAndChorusOnOneLoop, 60.0),
    share(SongKind::ContrastingVerseAndChorus, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 3] = [
    share(LinePlan::Chant, 50.0),
    share(LinePlan::ThreeHooksAndATail, 30.0),
    share(LinePlan::StatementRestatementDepartureReturn, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseOneLineTurning, 100.0)];

pub static HARD_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: HARD_ROCK,
    tempo: TempoBand {
        slowest: 112,
        fastest: 140,
    },
    keys: Shares::new(&GUITAR_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::SameFigureThinner,
    pre_chorus_tune: Some(&RIFF_ROCK),
    contrast: ContrastStrengths {
        height: Strength::Clear,
        busyness: Strength::Clear,
        long_notes: Strength::Slight,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Sometimes,
    grid: Grid::Sixteenths,
    key_change: KeyChange::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: Some(RiffStyle {
        job: Job::Chords,
        kind: RiffKind::GuitarRiff,
    }),
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 6,
        verse: 6,
        pre_chorus: 7,
        chorus: 8,
        bridge: 5,
        solo: 9,
        ending: 8,
        peak: 10,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
