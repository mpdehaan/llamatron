// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sunshine, as rough presets read from the retired sixties pop template's row: a strummed guitar, an organ on every
//! beat once the song lifts, a flute answering with a little run and taking the solo, block harmony voices, a bass
//! walking down from the octave, light bouncing drums with a tambourine on two and four, at 116 to 136 beats a minute,
//! in bright major keys. The research note (genres/SIXTIES_POP.md) says only bright major keys, stacked voices, light
//! and bouncing; every state and share is judgment, and the template's light swing is not written yet.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::constants::generators::{
    ANSWERING_PLAYER, BACKING_ORGAN, BACKUP_SINGERS, BASSIST, RHYTHM_GUITARIST,
};
use llamatron_model::schema::tables::constants::genres::{POP, SUNSHINE};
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
    CIRCLE_BRIDGE, CIRCLE_CHORUS, CIRCLE_VERSE, FALLING_BASS_BRIDGE, FALLING_BASS_CHORUS,
    FALLING_BASS_VERSE, FLAT_SEVEN_BRIDGE, FLAT_SEVEN_CHORUS, FLAT_SEVEN_VERSE, PRE_CHORUS,
    STEPPING_UP_BRIDGE, STEPPING_UP_CHORUS, STEPPING_UP_VERSE,
};
use crate::genres::strokes::{DOWN_UP_EIGHTHS, FOLK_STRUM, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_FALLING, ANSWER_RISING, HIGH_TRIAD_HELD, LITTLE_RUN_UP, ROOT_AND_FIFTH,
    ROOT_FIFTH_TO_OCTAVE, ROOT_HELD, TRIAD_HALVES, TRIAD_HELD, TRIAD_QUARTERS, WALKING_DOWN,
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
const FLUTE: i64 = 74;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Weighted<ChordLoop>; 4] = [
    share(FLAT_SEVEN_VERSE, 25.0),
    share(FALLING_BASS_VERSE, 25.0),
    share(CIRCLE_VERSE, 25.0),
    share(STEPPING_UP_VERSE, 25.0),
];

static CHORUS: [Weighted<ChordLoop>; 4] = [
    share(FLAT_SEVEN_CHORUS, 25.0),
    share(FALLING_BASS_CHORUS, 25.0),
    share(CIRCLE_CHORUS, 25.0),
    share(STEPPING_UP_CHORUS, 25.0),
];

static BRIDGE: [Weighted<ChordLoop>; 4] = [
    share(FLAT_SEVEN_BRIDGE, 25.0),
    share(FALLING_BASS_BRIDGE, 25.0),
    share(CIRCLE_BRIDGE, 25.0),
    share(STEPPING_UP_BRIDGE, 25.0),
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

/// The retired template's forms.
static WITH_A_BRIDGE_AND_A_BREAK: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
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

static FORMS: [Weighted<Form>; 3] = [
    share(&WITH_A_BRIDGE_AND_A_BREAK, 50.0),
    share(&WITH_A_BRIDGE, 30.0),
    share(&WITH_A_BREAK, 20.0),
];

static ARCS: [Weighted<Arc>; 2] = [share(Arc::RisingInSteps, 65.0), share(Arc::LoudChoruses, 35.0)];

/// The drummer: a side stick and the hats in quarters, then the template's light bouncing kick with the hats in
/// eighths, then the tambourine on two and four, then the tambourine on every eighth.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::SideStick,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(KitPieceKind::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(KitPieceKind::Tambourine, &[S, S, L, S, S, S, L, S])],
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

/// The organ: a pad held while light, then short beat chords, then quarter-note chords, then the chord an octave up
/// held (catalog: sixties pop, 12 and block chords).
static ORGAN_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::QuarterNoteChords),
        None,
    ],
};

static PLAYERS: [MemberStyle; 5] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Busy,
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
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&HIGH_TRIAD_HELD)],
        enters: [3, 5, 7, 9],
        accompaniment: BarRouting::KeysBand(&ORGAN_FIGURES),
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: FLUTE,
        musician: ANSWERING_PLAYER,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, Some(&LITTLE_RUN_UP), Some(&ANSWER_RISING), Some(&ANSWER_FALLING)],
        enters: [1, 6, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Voices,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        musician: BACKUP_SINGERS,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HALVES),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [5, 6, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_AND_FIFTH),
            Some(&WALKING_DOWN),
            Some(&ROOT_FIFTH_TO_OCTAVE),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Weighted<SongKind>; 1] = [share(SongKind::ContrastingVerseAndChorus, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Weighted<LinePlan>; 3] = [
    share(LinePlan::QuestionAndAnswerTwice, 50.0),
    share(LinePlan::HookEveryLine, 30.0),
    share(LinePlan::HookAnswerHookClose, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub(crate) static SUNSHINE_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: SUNSHINE,
    tempo: TempoLimits { slowest: 116, fastest: 136 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    kinds: WeightedChoices::new(&KINDS),
    chorus_writer: ChorusWriter::Expectation,
    chorus_plans: WeightedChoices::new(&CHORUS_PLANS),
    refrain_plans: WeightedChoices::new(&REFRAIN_PLANS),
    verse_plans: WeightedChoices::new(&VERSE_PLANS),
    thread: HookBorrowing::RhythmEcho,
    pre_chorus_tune: Some(&SIXTIES_POP),
    contrast: ContrastStrengths {
        height: Strength::Clear,
        busyness: Strength::Slight,
        long_notes: Strength::Clear,
        band: Strength::Clear,
    },
    pre_chorus_share: PreChorusShare::Sometimes,
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Pop,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 4,
        pre_chorus: 5,
        chorus: 7,
        bridge: 5,
        solo: 6,
        ending: 6,
        peak: 8,
    },
    arcs: WeightedChoices::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
