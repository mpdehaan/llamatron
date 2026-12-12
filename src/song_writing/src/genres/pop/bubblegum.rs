// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bubblegum, as rough presets read from the retired sixties pop template's row: a strummed guitar, an organ stabbing
//! the offbeats, a second organ answering and taking the solo, answering voices, roots in eighths on a picked bass,
//! a bouncing beat with handclaps, the chorus often first, at 124 to 140 beats a minute, in major keys on three
//! chords. The research note (genres/SIXTIES_POP.md) gives the simplest chords and the most repeated hook, straight
//! in; every state and share is judgment, and the template's light swing is not written yet.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::constants::generators::{
    BACKING_ORGAN, BACKUP_SINGERS, BASSIST, LEAD_ORGAN, RHYTHM_GUITARIST,
};
use llamatron_model::schema::tables::constants::genres::{BUBBLEGUM, POP};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
    MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{BarRouting, GuitarStyle, Job, KeysBandStyle, MemberStyle, MemberType};
use crate::chart::SectionKind;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{Arc, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::pop::{
    DOO_WOP_BRIDGE, DOO_WOP_CHORUS, DOO_WOP_VERSE, ONE_AND_FOUR_BRIDGE, ONE_AND_FOUR_CHORUS,
    ONE_AND_FOUR_VERSE, PRE_CHORUS, THREE_CHORD_BRIDGE, THREE_CHORD_CHORUS, THREE_CHORD_VERSE,
};
use crate::genres::strokes::{DOWN_UP_EIGHTHS, FOLK_STRUM, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, ROOT_EIGHTHS, ROOT_EIGHTHS_TO_OCTAVE,
    ROOT_QUARTERS, ROOT_WITH_THE_KICK, TRIAD_HELD, TRIAD_OFFBEATS, TRIAD_QUARTERS, VOICES_ANSWER,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::SIXTIES_POP;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::HookBorrowing;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const STEEL_GUITAR: i64 = 26;
const ORGAN: i64 = 19;
const SOLO_ORGAN: i64 = 17;
const VOICES: i64 = 53;
const PICKED_BASS: i64 = 35;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Weighted<ChordLoop>; 3] =
    [share(THREE_CHORD_VERSE, 50.0), share(ONE_AND_FOUR_VERSE, 25.0), share(DOO_WOP_VERSE, 25.0)];

static CHORUS: [Weighted<ChordLoop>; 3] = [
    share(THREE_CHORD_CHORUS, 50.0),
    share(ONE_AND_FOUR_CHORUS, 25.0),
    share(DOO_WOP_CHORUS, 25.0),
];

static BRIDGE: [Weighted<ChordLoop>; 3] = [
    share(THREE_CHORD_BRIDGE, 50.0),
    share(ONE_AND_FOUR_BRIDGE, 25.0),
    share(DOO_WOP_BRIDGE, 25.0),
];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&VERSE),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&CHORUS),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's forms, two of them opening on the chorus.
static CHORUS_FIRST_WITH_A_BREAK: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BREAK: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static CHORUS_FIRST: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&CHORUS_FIRST_WITH_A_BREAK, 50.0),
    share(&WITH_A_BREAK, 30.0),
    share(&CHORUS_FIRST, 20.0),
];

static ARCS: [Weighted<Arc>; 2] = [share(Arc::LoudChoruses, 60.0), share(Arc::Level, 40.0)];

/// The drummer: the hats in quarters, then the template's bouncing kick with the hats in eighths, then the
/// handclaps on two and four, then a tambourine on every eighth with them.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, L, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, L, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(KitPieceKind::Clap, &[N, N, L, N, N, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, N, L, L, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[
                (KitPieceKind::Clap, &[N, N, L, N, N, N, L, N]),
                (KitPieceKind::Tambourine, &[S, S, L, S, S, S, L, S]),
            ],
        },
    ],
    enters: [1, 4, 7, 10],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

/// The strummed guitar: half-note strums, then downstrokes on the beat, then the template's strum, then down and up
/// on every eighth. The retired sixties rhythm player's second level.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(HALF_STRUMS), Some(QUARTER_DOWNS), Some(FOLK_STRUM), Some(DOWN_UP_EIGHTHS)],
    spread: 12,
    loose_timing: 6,
};

/// The organ: a pad held while light, then short beat chords, then the short chords on the offbeats as written, then
/// hammered eighths at the fullest (catalog: sixties pop, 13 and block chords).
static ORGAN_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        None,
        Some(AccompanimentStyle::HammeredEighths),
    ],
};

static PLAYERS: [MemberStyle; 5] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        job: Job::Color,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ORGAN,
        musician: BACKING_ORGAN,
        player_type: MemberType::Busy,
        octave: ORGAN_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_OFFBEATS), Some(&TRIAD_HELD)],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::KeysBand(&ORGAN_FIGURES),
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SOLO_ORGAN,
        musician: LEAD_ORGAN,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Voices,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        musician: BACKUP_SINGERS,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, Some(&VOICES_ANSWER), Some(&TRIAD_QUARTERS), Some(&HIGH_TRIAD_HELD)],
        enters: [5, 5, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: PICKED_BASS,
        musician: BASSIST,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_QUARTERS),
            Some(&ROOT_WITH_THE_KICK),
            Some(&ROOT_EIGHTHS),
            Some(&ROOT_EIGHTHS_TO_OCTAVE),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Weighted<SongKind>; 1] = [share(SongKind::ContrastingVerseAndChorus, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Weighted<LinePlan>; 3] = [
    share(LinePlan::HookEveryLine, 50.0),
    share(LinePlan::Chant, 30.0),
    share(LinePlan::ThreeHooksAndATail, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 2] =
    [share(LinePlan::VerseTwoPairs, 60.0), share(LinePlan::VerseOneLineTurning, 40.0)];

pub(crate) static BUBBLEGUM_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: BUBBLEGUM,
    tempo: TempoLimits { slowest: 124, fastest: 140 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    kinds: WeightedChoices::new(&KINDS),
    chorus_writer: ChorusWriter::StockHookExpectedRest,
    chorus_plans: WeightedChoices::new(&CHORUS_PLANS),
    refrain_plans: WeightedChoices::new(&REFRAIN_PLANS),
    verse_plans: WeightedChoices::new(&VERSE_PLANS),
    thread: HookBorrowing::SameFigureThinner,
    pre_chorus_tune: Some(&SIXTIES_POP),
    contrast: ContrastStrengths {
        height: Strength::Slight,
        busyness: Strength::None,
        long_notes: Strength::None,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Rare,
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Pop,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 5,
        verse: 6,
        pre_chorus: 7,
        chorus: 8,
        bridge: 5,
        solo: 6,
        ending: 7,
        peak: 8,
    },
    arcs: WeightedChoices::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
