// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Folk rock, as rough presets read from the retired rock template's row: a clean guitar picking the chord's strings
//! one by one, then strumming, light drums with a tambourine, roots and fifths on the bass, harmony voices in the
//! chorus and a sparing lead guitar, at 108 to 132 beats a minute, in major keys with the flat seventh borrowed and,
//! now and then, a minor key. The research note (genres/ROCK.md, "Country Rock and Folk Rock") gives the picked or
//! strummed guitar first, light drums, a sparing lead, stacked close harmonies and held endings; every state and
//! share is judgment.

use llamatron_music_theory::numeral::{KeyScale, FLAT_VI, FLAT_VII, I, IV, V, VI, VII};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{BACKUP_SINGERS, BASSIST, LEAD_GUITARIST, RHYTHM_GUITARIST};
use llamatron_names::genre_names::{FOLK_ROCK, ROCK};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_VOICES_TRACK,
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
use crate::genres::strokes::{ARPEGGIO_UP_DOWN, DOWN_UP_EIGHTHS, FOLK_STRUM, PICKED_HALVES};
use crate::genres::ways::{
    ANSWER_AT_THE_END, HIGH_TRIAD_HELD, ROOT_AND_FIFTH, ROOT_FIFTH_TO_OCTAVE, ROOT_HELD,
    TRIAD_HELD, VOICES_ANSWER,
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
const LEAD_GUITAR: i64 = 31;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static MAJOR_VERSE: [Share<ChordLoop>; 4] = [
    share(&[I, FLAT_VII, IV, I], 35.0),
    share(&[I, FLAT_VII, I, FLAT_VII], 25.0),
    share(&[I, IV, I, IV], 25.0),
    share(&[I, VI, IV, V], 15.0),
];

static MAJOR_PRE_CHORUS: [Share<ChordLoop>; 2] = [
    share(&[IV, IV, V, V], 60.0),
    share(&[FLAT_VII, FLAT_VII, IV, IV], 40.0),
];

static MAJOR_CHORUS: [Share<ChordLoop>; 3] = [
    share(&[IV, I, V, I], 40.0),
    share(&[IV, FLAT_VII, I, I], 35.0),
    share(&[IV, V, I, VI], 25.0),
];

static MAJOR_BRIDGE: [Share<ChordLoop>; 2] = [
    share(&[FLAT_VII, IV, FLAT_VII, V], 50.0),
    share(&[FLAT_VI, FLAT_VII, FLAT_VI, FLAT_VII], 50.0),
];

/// The retired template's "minor two chord": the home chord and the major chord a whole step under it.
static MINOR_VERSE: [Share<ChordLoop>; 1] = [share(&[I, VII, I, VII], 100.0)];

static MINOR_PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[IV, IV, VII, VII], 100.0)];

static MINOR_CHORUS: [Share<ChordLoop>; 1] = [share(&[VI, VII, I, I], 100.0)];

static MINOR_BRIDGE: [Share<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static HARMONY: [Share<ScaleHarmony>; 2] = [
    share(
        ScaleHarmony {
            scale: KeyScale::Major,
            verse: Shares::new(&MAJOR_VERSE),
            pre_chorus: Shares::new(&MAJOR_PRE_CHORUS),
            chorus: Shares::new(&MAJOR_CHORUS),
            bridge: Shares::new(&MAJOR_BRIDGE),
            approach: V,
        },
        85.0,
    ),
    share(
        ScaleHarmony {
            scale: KeyScale::Minor,
            verse: Shares::new(&MINOR_VERSE),
            pre_chorus: Shares::new(&MINOR_PRE_CHORUS),
            chorus: Shares::new(&MINOR_CHORUS),
            bridge: Shares::new(&MINOR_BRIDGE),
            approach: VII,
        },
        15.0,
    ),
];

/// The retired template's three forms, with its eight-bar intro and sixteen-bar verse.
static WITH_A_SOLO: [FormSection; 9] = [
    section(Part::Intro, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Solo, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static VERSE_AND_CHORUS: [FormSection; 7] = [
    section(Part::Intro, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 8] = [
    section(Part::Intro, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&WITH_A_SOLO, 40.0),
    share(&VERSE_AND_CHORUS, 35.0),
    share(&WITH_A_BRIDGE, 25.0),
];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::RisingInSteps, 60.0),
    share(Arc::OneLongClimb, 40.0),
];

/// The light drummer: the kick and a side stick alone, then the snare and the hats in eighths, then the tambourine,
/// then the ride.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[P, N, N, N, P, N, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, N, S, N, P, N, S, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[(Drum::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(Drum::Tambourine, &[N, N, L, N, N, N, L, N])],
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
    bars: [
        Some(PICKED_HALVES),
        Some(ARPEGGIO_UP_DOWN),
        Some(FOLK_STRUM),
        Some(DOWN_UP_EIGHTHS),
    ],
    spread: 14,
    loose_timing: 6,
};

/// The bass: the two-feel, root and fifth with a pickup into each next root, once the song moves (catalog 29).
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, Some(AccompanimentStyle::TwoFeel), None, None],
};

static PLAYERS: [PlayerStyle; 4] = [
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
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        musician: LEAD_GUITARIST,
        player_type: PlayerType::LeavesMostOut,
        octave: LEAD_OCTAVE,
        ways: [None, None, None, Some(&ANSWER_AT_THE_END)],
        enters: [1, 3, 6, 7],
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
            Some(&TRIAD_HELD),
            Some(&HIGH_TRIAD_HELD),
            Some(&VOICES_ANSWER),
        ],
        enters: [4, 5, 6, 8],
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
            Some(&ROOT_HELD),
            Some(&ROOT_AND_FIFTH),
            Some(&ROOT_FIFTH_TO_OCTAVE),
        ],
        enters: [1, 4, 6, 7],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 3] = [
    share(SongKind::VerseAndChorusOnOneLoop, 50.0),
    share(SongKind::VerseWithRefrain, 30.0),
    share(SongKind::ContrastingVerseAndChorus, 20.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 3] = [
    share(LinePlan::TwoPairs, 50.0),
    share(LinePlan::QuestionAndAnswerTwice, 30.0),
    share(LinePlan::HookEveryLine, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 2] = [
    share(LinePlan::VerseTwoPairs, 60.0),
    share(LinePlan::VerseLineAndAnswer, 40.0),
];

pub static FOLK_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: FOLK_ROCK,
    tempo: TempoBand {
        slowest: 108,
        fastest: 132,
    },
    keys: Shares::new(&GUITAR_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::RhythmEcho,
    pre_chorus_tune: Some(&SIXTIES_POP),
    contrast: ContrastStrengths {
        height: Strength::Slight,
        busyness: Strength::Slight,
        long_notes: Strength::Clear,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Rare,
    grid: Grid::Eighths,
    key_change: KeyChange::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 3,
        verse: 4,
        pre_chorus: 5,
        chorus: 6,
        bridge: 4,
        solo: 6,
        ending: 5,
        peak: 7,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: CLEAN_GUITAR,
};
