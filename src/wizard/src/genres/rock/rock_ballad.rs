// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rock ballad, as rough presets read from the retired rock template's row: a clean guitar picking the chord's
//! strings, an organ holding the chords once the song lifts, roots held on the bass, harmony voices in the big
//! choruses and a guitar solo, at 64 to 80 beats a minute, in major keys nine songs in ten. The research note
//! (genres/ROCK.md) gives keys or a clean guitar alone first and the band entering at a chorus; every state and share
//! is judgment.

use llamatron_music_theory::numeral::{KeyScale, I, III, IV, V, VI, VII};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{
    BACKING_ORGAN, BACKUP_SINGERS, BASSIST, LEAD_GUITARIST, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{ROCK, ROCK_BALLAD};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
    MSG_WIZARD_VOICES_TRACK,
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
use crate::genres::strokes::{ARPEGGIO_UP_DOWN, FOLK_STRUM, HALF_STRUMS, PICKED_HALVES};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, ROOT_AND_FIFTH_HALVES,
    ROOT_AND_FIFTH_SPACED, ROOT_HELD, TRIAD_HELD,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::BALLAD;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const CLEAN_GUITAR: i64 = 28;
const ORGAN: i64 = 19;
const LEAD_GUITAR: i64 = 31;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "one five six four", "six four one five", "one five four" and "four chord".
static MAJOR_VERSE: [Share<ChordLoop>; 4] = [
    share(&[I, IV, VI, V], 35.0),
    share(&[VI, IV, I, V], 20.0),
    share(&[I, V, IV, IV], 15.0),
    share(&[I, VI, IV, V], 30.0),
];

static MAJOR_PRE_CHORUS: [Share<ChordLoop>; 2] =
    [share(&[IV, IV, V, V], 60.0), share(&[VI, IV, V, V], 40.0)];

static MAJOR_CHORUS: [Share<ChordLoop>; 3] = [
    share(&[I, V, VI, IV], 55.0),
    share(&[IV, I, V, V], 15.0),
    share(&[IV, V, I, VI], 30.0),
];

static MAJOR_BRIDGE: [Share<ChordLoop>; 3] = [
    share(&[VI, IV, I, V], 50.0),
    share(&[IV, V, VI, VI], 20.0),
    share(&[IV, IV, V, V], 30.0),
];

/// The retired template's "minor anthem".
static MINOR_VERSE: [Share<ChordLoop>; 1] = [share(&[I, VI, III, VII], 100.0)];

static MINOR_PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[IV, VI, VII, VII], 100.0)];

static MINOR_CHORUS: [Share<ChordLoop>; 1] = [share(&[VI, III, VII, I], 100.0)];

static MINOR_BRIDGE: [Share<ChordLoop>; 1] = [share(&[IV, VI, VII, VII], 100.0)];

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
        90.0,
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
        10.0,
    ),
];

/// The retired template's forms, with its sixteen-bar solo.
static WITH_A_SOLO: [FormSection; 10] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Solo, 16),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 8] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static PRE_CHORUS_AND_A_SOLO: [FormSection; 10] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::PreChorus, 4),
    section(Part::Chorus, 8),
    section(Part::Verse, 8),
    section(Part::PreChorus, 4),
    section(Part::Chorus, 8),
    section(Part::Solo, 16),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&WITH_A_SOLO, 45.0),
    share(&WITH_A_BRIDGE, 30.0),
    share(&PRE_CHORUS_AND_A_SOLO, 25.0),
];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::OneLongClimb, 55.0),
    share(Arc::RisingInSteps, 45.0),
];

/// The drummer: a side stick and the hats in quarters, then the snare and the hats in eighths, then the hats half
/// open, then the ride.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[P, N, N, N, P, S, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, N, S, N, P, N, S, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, P, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, P, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, P, N, N],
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
    fills: FillStyle::BeatOfSilence,
};

/// The clean guitar: the strings picked a beat apart, then picked up and down the chord, then half-note strums,
/// then the template's strum.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some(PICKED_HALVES),
        Some(ARPEGGIO_UP_DOWN),
        Some(HALF_STRUMS),
        Some(FOLK_STRUM),
    ],
    spread: 14,
    loose_timing: 6,
};

/// The organ: a pad held while light, then quarter-note chords, then the rocking broken chord, then the chord an
/// octave up held (catalog 12, 119).
static ORGAN_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::QuarterNoteChords),
        Some(AccompanimentStyle::RockingBrokenChord),
        None,
    ],
};

/// The bass: root and fifth as written, then pumping eighths at the peak (catalog: 30 at the peak).
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, None, None, Some(AccompanimentStyle::PumpingEighths)],
};

static PLAYERS: [PlayerStyle; 5] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: CLEAN_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: PlayerType::Busy,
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
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ORGAN,
        musician: BACKING_ORGAN,
        player_type: PlayerType::Anchors,
        octave: ORGAN_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [5, 6, 8, 10],
        accompaniment: Accompaniment::KeysBand(&ORGAN_FIGURES),
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        musician: LEAD_GUITARIST,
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
        ways: [None, None, Some(&TRIAD_HELD), Some(&HIGH_TRIAD_HELD)],
        enters: [7, 7, 7, 9],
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
            Some(&ROOT_AND_FIFTH_SPACED),
            Some(&ROOT_HELD),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 1] = [share(SongKind::ContrastingVerseAndChorus, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 3] = [
    share(LinePlan::HookAnswerHookClose, 50.0),
    share(LinePlan::QuestionAndAnswerTwice, 30.0),
    share(LinePlan::BuildToTheHook, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static ROCK_BALLAD_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ROCK_BALLAD,
    tempo: TempoBand {
        slowest: 64,
        fastest: 80,
    },
    keys: Shares::new(&GUITAR_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::Expectation,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::RhythmEcho,
    pre_chorus_tune: Some(&BALLAD),
    contrast: ContrastStrengths {
        height: Strength::Strong,
        busyness: Strength::Clear,
        long_notes: Strength::Strong,
        band: Strength::Strong,
    },
    pre_chorus_share: PreChorusShare::Often,
    grid: Grid::Sixteenths,
    key_change: KeyChange::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Ballad,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 2,
        verse: 3,
        pre_chorus: 5,
        chorus: 7,
        bridge: 4,
        solo: 9,
        ending: 6,
        peak: 10,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: CLEAN_GUITAR,
};
