// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Shuffle, as rough presets read from the retired blues template's row: twelve-bar choruses, a guitar chugging on
//! power chords, a harmonica answering and taking the solos, a boogie bass walking, the hats on every eighth and the
//! kick on every beat, at 110 to 132 beats a minute, in major keys. The research note (genres/BLUES.md) gives the
//! long-short pair on every beat and the bass walking. The band and the drums play on triplets, each pair long and
//! short; the boogie guitar's sixth and the answers in the second bar of every line are not written yet. Every state
//! and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::constants::generators::{
    ANSWERING_PLAYER, BASSIST, RHYTHM_GUITARIST,
};
use llamatron_model::schema::tables::constants::genres::{BLUES, SHUFFLE};
use llamatron_music_theory::numeral::KeyScale;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK,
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
use crate::genres::blues::{APPROACH, BRIDGE, PRE_CHORUS, QUICK_CHANGE, SLOW_CHANGE, TWELVE_BAR};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::strokes::{BOOGIE_CHUG, CHOPS_TWO_FOUR, EIGHTH_DOWNS, PALM_MUTED};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_FALLING, ANSWER_RISING, BOOGIE_EIGHTHS, BOOGIE_UP_AND_BACK,
    POWER_RINGING, ROOT_AND_FIFTH_HALVES, ROOT_HELD, TRIAD_HELD,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{G, L, N, P, S};
use crate::verse_tune::HookBorrowing;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const GUITAR: i64 = 28;
const HARMONICA: i64 = 23;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

/// The retired template's twelve-bar progressions, the quick change the commonest.
static CHORUSES: [Weighted<ChordLoop>; 3] =
    [share(QUICK_CHANGE, 50.0), share(TWELVE_BAR, 33.0), share(SLOW_CHANGE, 17.0)];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&CHORUSES),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&CHORUSES),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: APPROACH,
    },
    100.0,
)];

/// The retired template's forms, every chorus and solo twelve bars.
static TWO_SOLOS_AND_A_THIRD: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static TWO_SOLOS_TOGETHER: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static TWO_SOLOS_APART: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&TWO_SOLOS_AND_A_THIRD, 45.0),
    share(&TWO_SOLOS_TOGETHER, 35.0),
    share(&TWO_SOLOS_APART, 20.0),
];

static ARCS: [Weighted<Arc>; 2] = [share(Arc::RisingInSteps, 65.0), share(Arc::Level, 35.0)];

/// The drummer: the hats in quarters and the kick on one and three, then the template's plain shuffle with the kick
/// on every beat, then the kick on one and three with a soft pickup before each, then the ride with ghost notes on the
/// snare between the beats, the double shuffle, kept as ghosts so the backbeat stands out (the drumming styles) (the drumming research: a shuffle's kick on one and three with pickups, or on every beat).
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, S],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[G, G, L, G, G, G, L, G],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
    ],
    enters: [1, 4, 6, 8],
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist over held power chords: chops on two and four, then palm-muted eighths, then the shuffle's chug,
/// then downstrokes on every eighth. The retired blues rhythm player's second level.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [Some(CHOPS_TWO_FOUR), Some(PALM_MUTED), Some(BOOGIE_CHUG), Some(EIGHTH_DOWNS)],
    spread: 10,
    loose_timing: 6,
};

/// The bass: a walking line, quarters climbing each chord and stepping a half step into the next root, once the
/// shuffle moves; the boogie lines as written above it.
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, Some(AccompanimentStyle::WalkingBass), None, None] };

static PLAYERS: [MemberStyle; 3] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&POWER_RINGING), Some(&POWER_RINGING), Some(&POWER_RINGING)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR_STROKES),
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: HARMONICA,
        musician: ANSWERING_PLAYER,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_FALLING), Some(&ANSWER_RISING)],
        enters: [1, 4, 6, 8],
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
            Some(&ROOT_AND_FIFTH_HALVES),
            Some(&ROOT_HELD),
            Some(&BOOGIE_EIGHTHS),
            Some(&BOOGIE_UP_AND_BACK),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Weighted<SongKind>; 1] = [share(SongKind::TwelveBar, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Weighted<LinePlan>; 1] =
    [share(LinePlan::StatementRestatementDepartureReturn, 100.0)];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 2] =
    [share(TwelveBarForm::SungLines, 60.0), share(TwelveBarForm::RiffChorus, 40.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub(crate) static SHUFFLE_PRESETS: Subgenre = Subgenre {
    genre: BLUES,
    name: SHUFFLE,
    tempo: TempoLimits { slowest: 110, fastest: 132 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    kinds: WeightedChoices::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: WeightedChoices::new(&CHORUS_PLANS),
    refrain_plans: WeightedChoices::new(&REFRAIN_PLANS),
    verse_plans: WeightedChoices::new(&VERSE_PLANS),
    thread: HookBorrowing::SameFigureThinner,
    pre_chorus_tune: None,
    contrast: ContrastStrengths {
        height: Strength::None,
        busyness: Strength::None,
        long_notes: Strength::None,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: RhythmGrid::Triplets,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Blues,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 5,
        verse: 5,
        pre_chorus: 5,
        chorus: 5,
        bridge: 5,
        solo: 6,
        ending: 8,
        peak: 9,
    },
    arcs: WeightedChoices::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
