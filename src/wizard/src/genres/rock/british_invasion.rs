// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! British invasion, as rough presets read from the retired rock template's row: a strummed guitar, a tambourine on
//! two and four, the kick on one, three and the and of three, roots and fifths on the bass, harmony voices in the
//! chorus and a guitar solo, at 126 to 150 beats a minute, in major keys with the flat seventh borrowed. The research
//! note (genres/ROCK.md) says only tight songs, sung harmonies and chords richer than three; every state, share and
//! the minor key's absence are judgment.

use llamatron_music_theory::numeral::{KeyScale, FLAT_VII, I, II, III, IV, V, VI};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{BACKUP_SINGERS, BASSIST, LEAD_GUITARIST, RHYTHM_GUITARIST};
use llamatron_names::genre_names::{BRITISH_INVASION, ROCK};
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
use crate::genres::strokes::{DOWN_UP_EIGHTHS, FOLK_STRUM, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, ROOT_FIFTH_TO_OCTAVE, ROOT_HELD, TRIAD_HELD,
    TRIAD_QUARTERS,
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
const STEEL_GUITAR: i64 = 26;
const LEAD_GUITAR: i64 = 31;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
const CLEAN_GUITAR: i64 = 28;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Share<ChordLoop>; 5] = [
    share(&[I, IV, I, V], 25.0),
    share(&[I, VI, IV, V], 25.0),
    share(&[I, FLAT_VII, IV, I], 20.0),
    share(&[I, III, IV, V], 15.0),
    share(&[I, IV, I, IV], 15.0),
];

static PRE_CHORUS: [Share<ChordLoop>; 2] =
    [share(&[IV, IV, V, V], 60.0), share(&[II, II, V, V], 40.0)];

static CHORUS: [Share<ChordLoop>; 4] = [
    share(&[IV, V, I, I], 30.0),
    share(&[IV, V, I, VI], 30.0),
    share(&[IV, I, V, I], 25.0),
    share(&[IV, I, IV, V], 15.0),
];

static BRIDGE: [Share<ChordLoop>; 3] = [
    share(&[IV, IV, V, V], 40.0),
    share(&[II, V, II, V], 30.0),
    share(&[FLAT_VII, IV, FLAT_VII, V], 30.0),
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

/// The retired template's two forms with a chorus; its forms built on a middle eight, with no chorus, are refrain
/// forms the wizard cannot write yet.
static WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 10] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Solo, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static SHORT: [FormSection; 6] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 2] = [share(&WITH_A_BRIDGE_AND_A_SOLO, 70.0), share(&SHORT, 30.0)];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::RisingInSteps, 70.0),
    share(Arc::LoudChoruses, 30.0),
];

/// The drummer: the hats in quarters, then the half-open hat in eighths accented on every beat over the kick on one,
/// the "and" of two, three and its "and" (the drumming styles' British beat, after Hurry, Phillips and Richards 2001:
/// a driving emphasis on all the beats), then the tambourine joining, then harder. General MIDI has no half-open hat:
/// the open hat stands for it.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, S, N, N, N, S, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, L, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, S, L, S, L, S, L, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, L, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, S, L, S, L, S, L, S],
            others: &[(Drum::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, L, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, S, L, S, L, S, L, S],
            others: &[(Drum::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
    ],
    enters: [1, 4, 6, 9],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

/// The strummed guitar: half-note strums, then downstrokes on the beat, then the template's strum, then down and up
/// on every eighth. The spread and looseness are the retired rock rhythm player's second level.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some(HALF_STRUMS),
        Some(QUARTER_DOWNS),
        Some(FOLK_STRUM),
        Some(DOWN_UP_EIGHTHS),
    ],
    spread: 14,
    loose_timing: 6,
};

/// The bass: the root held while light, the early two-feel, then the later pumping eighths, then root and fifth up to
/// the octave as written (catalog: 29 early, 30 later).
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::TwoFeel),
        Some(AccompanimentStyle::PumpingEighths),
        None,
    ],
};

static PLAYERS: [PlayerStyle; 4] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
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
            Some(&TRIAD_HELD),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [5, 6, 8, 10],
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
            Some(&ROOT_HELD),
            Some(&ROOT_FIFTH_TO_OCTAVE),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::VerseWithRefrain, 60.0),
    share(SongKind::ContrastingVerseAndChorus, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 3] = [
    share(LinePlan::QuestionAndAnswerTwice, 50.0),
    share(LinePlan::HookAnswerHookClose, 30.0),
    share(LinePlan::StatementRestatementDepartureReturn, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static BRITISH_INVASION_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: BRITISH_INVASION,
    tempo: TempoBand {
        slowest: 126,
        fastest: 150,
    },
    keys: Shares::new(&GUITAR_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockHookExpectedRest,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::RhythmEcho,
    pre_chorus_tune: Some(&SIXTIES_POP),
    contrast: ContrastStrengths {
        height: Strength::Slight,
        busyness: Strength::Slight,
        long_notes: Strength::Slight,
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
        intro: 4,
        verse: 5,
        pre_chorus: 6,
        chorus: 7,
        bridge: 5,
        solo: 7,
        ending: 8,
        peak: 8,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: CLEAN_GUITAR,
};
