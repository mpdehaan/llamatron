// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texas shuffle, as rough presets read from the retired blues template's row: twelve-bar choruses, a guitar
//! muting on the beat and sounding its chords on the upbeats, a lead guitar that sings the tune and takes up to three
//! solos in a row, a boogie bass walking, and both hands on the shuffle, the ride over a snare between the beats, at
//! 116 to 140 beats a minute, in major keys. The research note (genres/BLUES.md, "The Texas shuffle") gives the bass
//! walking in quarters, the guitar on the upbeats with a heavy down-up stroke while muting, swung hard, the guitar
//! forward. The band and the drums play on triplets, swung. Every state and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::constants::generators::{
    BASSIST, LEAD_GUITARIST, RHYTHM_GUITARIST,
};
use llamatron_model::schema::tables::constants::genres::{BLUES, TEXAS_SHUFFLE};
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
use crate::genres::blues::{APPROACH, BRIDGE, PRE_CHORUS, QUICK_CHANGE, TWELVE_BAR};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::strokes::{MUTED_UPBEATS, OFFBEAT_STABS, OFFBEAT_UPS, OFFBEAT_UPS_HALF};
use crate::genres::ways::{
    BOOGIE_UP_AND_BACK, ROOT_AND_FIFTH_HALVES, ROOT_HELD, ROOT_QUARTERS, TRIAD_HELD,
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
const LEAD_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

static CHORUSES: [Weighted<ChordLoop>; 2] = [share(QUICK_CHANGE, 60.0), share(TWELVE_BAR, 40.0)];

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
static THREE_SOLOS_TOGETHER: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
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

static TWO_PAIRS_OF_SOLOS: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&THREE_SOLOS_TOGETHER, 50.0),
    share(&TWO_SOLOS_TOGETHER, 30.0),
    share(&TWO_PAIRS_OF_SOLOS, 20.0),
];

static ARCS: [Weighted<Arc>; 2] = [share(Arc::RisingInSteps, 60.0), share(Arc::OneLongClimb, 40.0)];

/// The drummer: the hats in a plain shuffle, then the template's both hands, the ride over ghost notes on the snare,
/// then the kick on one and three with a soft pickup before each under it, then the hats half open with the ghosts (the
/// drumming research: the Texas shuffle leans on one and three).
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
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
        DrumBar {
            kick: &[L, N, N, S, L, N, N, S],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[S, S, L, S, S, S, L, S],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, S],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[S, S, L, S, S, S, L, S],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
    ],
    enters: [1, 4, 6, 8],
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist: up on the ands of two and four, then up on every and, then muting on the beat and sounding up on
/// the and, then short stabs on every and. The retired blues rhythm player's third level: loose.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [Some(OFFBEAT_UPS_HALF), Some(OFFBEAT_UPS), Some(MUTED_UPBEATS), Some(OFFBEAT_STABS)],
    spread: 12,
    loose_timing: 12,
};

/// The bass: the root in quarters as written, then a walking line into each next root once the shuffle is strong.
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, None, Some(AccompanimentStyle::WalkingBass), None] };

static PLAYERS: [MemberStyle; 3] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR_STROKES),
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        musician: LEAD_GUITARIST,
        player_type: MemberType::ShowsOff,
        octave: LEAD_OCTAVE,
        ways: [None, None, None, None],
        enters: [1, 1, 1, 1],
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
            Some(&ROOT_QUARTERS),
            Some(&ROOT_HELD),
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
    [share(TwelveBarForm::RiffChorus, 60.0), share(TwelveBarForm::SungLines, 40.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub(crate) static TEXAS_SHUFFLE_PRESETS: Subgenre = Subgenre {
    genre: BLUES,
    name: TEXAS_SHUFFLE,
    tempo: TempoLimits { slowest: 116, fastest: 140 },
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
    tune_sound: LEAD_GUITAR,
};
