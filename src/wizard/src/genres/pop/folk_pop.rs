// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Folk pop, as rough presets read from the retired sixties pop template's row: a clean guitar picking the chord's
//! strings, then strumming, a harmonica answering and taking the solo, close harmony voices, roots and fifths on the
//! bass, gentle drums on a side stick with a tambourine on every eighth, at 108 to 128 beats a minute, in major keys
//! with the flat seventh borrowed. The research note (genres/SIXTIES_POP.md) gives acoustic guitars, close voices and
//! gentle drums; every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, FLAT_VII, I, IV, V};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{
    ANSWERING_PLAYER, BACKUP_SINGERS, BASSIST, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{FOLK_POP, POP};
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
use crate::genres::pop::{
    DOO_WOP_BRIDGE, DOO_WOP_CHORUS, DOO_WOP_VERSE, FLAT_SEVEN_BRIDGE, FLAT_SEVEN_CHORUS,
    FLAT_SEVEN_VERSE, ONE_AND_FOUR_BRIDGE, ONE_AND_FOUR_CHORUS, ONE_AND_FOUR_VERSE, PRE_CHORUS,
};
use crate::genres::strokes::{ARPEGGIO_UP_DOWN, FOLK_STRUM, HALF_STRUMS, PICKED_HALVES};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_FALLING, HIGH_TRIAD_HELD, LITTLE_RUN_UP, ROOT_AND_FIFTH,
    ROOT_FIFTH_TO_OCTAVE, ROOT_HELD, TRIAD_HELD, TRIAD_QUARTERS,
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
const HARMONICA: i64 = 23;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "modal", "doo-wop", "one and four" and "borrowed flat seven".
static VERSE: [Share<ChordLoop>; 4] = [
    share(&[I, FLAT_VII, I, FLAT_VII], 30.0),
    share(DOO_WOP_VERSE, 25.0),
    share(ONE_AND_FOUR_VERSE, 25.0),
    share(FLAT_SEVEN_VERSE, 20.0),
];

static CHORUS: [Share<ChordLoop>; 4] = [
    share(&[I, IV, FLAT_VII, IV], 30.0),
    share(DOO_WOP_CHORUS, 25.0),
    share(ONE_AND_FOUR_CHORUS, 25.0),
    share(FLAT_SEVEN_CHORUS, 20.0),
];

static BRIDGE: [Share<ChordLoop>; 4] = [
    share(&[IV, IV, V, V], 30.0),
    share(DOO_WOP_BRIDGE, 25.0),
    share(ONE_AND_FOUR_BRIDGE, 25.0),
    share(FLAT_SEVEN_BRIDGE, 20.0),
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

/// The retired template's forms, with its sixteen-bar verse; its outro is left to the ending.
static WITH_A_BREAK: [FormSection; 9] = [
    section(Part::Intro, 4),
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
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 8] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&WITH_A_BREAK, 45.0),
    share(&VERSE_AND_CHORUS, 35.0),
    share(&WITH_A_BRIDGE, 20.0),
];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::RisingInSteps, 55.0),
    share(Arc::OneLongClimb, 45.0),
];

/// The gentle drummer: the template's kick on one and three under a side stick, then the hats in quarters, then the
/// tambourine on every eighth, then the snare in place of the side stick.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[P, N, N, N, P, N, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[N, N, N, N, N, N, N, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[(Drum::Tambourine, &[S, S, L, S, S, S, L, S])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[(Drum::Tambourine, &[S, S, L, S, S, S, L, S])],
        },
    ],
    enters: [1, 4, 6, 9],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

/// The clean guitar: the strings picked a beat apart, then the template's picking up and down the chord, then
/// half-note strums, then the template's strum.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some(PICKED_HALVES),
        Some(ARPEGGIO_UP_DOWN),
        Some(HALF_STRUMS),
        Some(FOLK_STRUM),
    ],
    spread: 12,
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
        sound: HARMONICA,
        musician: ANSWERING_PLAYER,
        player_type: PlayerType::LeavesMostOut,
        octave: LEAD_OCTAVE,
        ways: [
            None,
            Some(&ANSWER_AT_THE_END),
            Some(&LITTLE_RUN_UP),
            Some(&ANSWER_FALLING),
        ],
        enters: [1, 5, 7, 9],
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
        enters: [5, 5, 7, 9],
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
        enters: [1, 4, 6, 9],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::VerseWithRefrain, 60.0),
    share(SongKind::VerseAndChorusOnOneLoop, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 2] = [
    share(LinePlan::TwoPairs, 60.0),
    share(LinePlan::QuestionAndAnswerTwice, 40.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseTwoPairs, 100.0)];

pub static FOLK_POP_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: FOLK_POP,
    tempo: TempoBand {
        slowest: 108,
        fastest: 128,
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
        busyness: Strength::None,
        long_notes: Strength::Slight,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Never,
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
