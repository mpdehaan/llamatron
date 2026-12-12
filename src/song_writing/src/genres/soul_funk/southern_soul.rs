// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Southern soul, as rough presets read from the retired soul and funk template's row: a guitar chopping on two and
//! four, an organ holding the chords, horns in long notes and stabs, a second organ taking the solo, a sparse,
//! syncopated bass, a laid-back backbeat with a pushing kick, at 96 to 112 beats a minute, in major keys on plagal
//! loops. The research note (genres/SOUL_FUNK.md) gives slower and heavier, the backbeat laid back, horns in long
//! notes and stabs, and (in "More Soul and Funk") a dead bass out of the kick's way. The template's verse ends on the
//! hook: until the wizard writes refrain forms, each such verse is written as a verse and a four-bar chorus that
//! holds the refrain. Its twelve-bar progression is left out, since its verses are eight bars. Every state and
//! share is judgment.

use llamatron_model::objects::generators::constants::generators::{
    BACKING_ORGAN, BASSIST, HORN_SECTION, LEAD_ORGAN, RHYTHM_GUITARIST,
};
use llamatron_model::schema::tables::constants::genres::{FUNK_GENRE, SOUTHERN_SOUL};
use llamatron_music_theory::numeral::{KeyScale, FLAT_VII, I, IV, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_ORGAN_TRACK,
};

use crate::band::{hit, BarRouting, GuitarStyle, HitTone, Job, MemberStyle, MemberType, Way};
use crate::chart::SectionKind;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{Arc, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::HORN_KEYS;
use crate::genres::soul_funk::{
    PRE_CHORUS, THREE_CHORD, THREE_CHORD_BRIDGE, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::genres::strokes::{CHOPS_TWO_FOUR, CHOPS_WITH_PICKUP, HALF_STRUMS, ONE_STRUM};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_FALLING, DOTTED_QUARTER, EIGHTH, FOUR, FOUR_AND, HIGH_TRIAD_HELD,
    HORN_ANSWER_LATE, HORN_STAB_ON_ONE, ONE, ROOT_HELD, ROOT_QUARTERS, ROOT_WITH_THE_KICK,
    THREE_AND, TRIAD_HALVES, TRIAD_HELD, TRIAD_QUARTERS,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::FUNK_AND_SOUL;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{Touch, L, N, P, S};
use crate::verse_tune::HookBorrowing;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const GUITAR: i64 = 28;
const ORGAN: i64 = 17;
const HORNS: i64 = 62;
const SOLO_ORGAN: i64 = 19;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 4;
const ORGAN_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;
/// The bars of the chorus that holds a verse's refrain.
const REFRAIN_BARS: usize = 4;

/// The root long on one, then a late root, the fifth and the sixth: the retired template's "sparse and syncopated".
static SPARSE_SYNCOPATED: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
        hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Fifth, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Sixth, Touch::Soft),
    ],
};

/// The retired template's "plagal", "two chord vamp" and "three chord".
static VERSE: [Weighted<ChordLoop>; 3] =
    [share(&[I, I, IV, IV], 45.0), share(TWO_CHORD_VAMP, 30.0), share(THREE_CHORD, 25.0)];

static CHORUS: [Weighted<ChordLoop>; 3] =
    [share(&[FLAT_VII, IV, I, I], 45.0), share(TWO_CHORD_VAMP, 30.0), share(THREE_CHORD, 25.0)];

static BRIDGE: [Weighted<ChordLoop>; 3] =
    [share(&[V, V, IV, IV], 45.0), share(TWO_CHORD_BRIDGE, 30.0), share(THREE_CHORD_BRIDGE, 25.0)];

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

/// The retired template's "verses with a bridge and a solo", each verse followed by its refrain.
static VERSES_WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 14] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Solo, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Ending, 2),
];

static WITH_A_CHORUS: [FormSection; 9] = [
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

static VERSES_AND_A_BRIDGE: [FormSection; 11] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&VERSES_WITH_A_BRIDGE_AND_A_SOLO, 50.0),
    share(&WITH_A_CHORUS, 30.0),
    share(&VERSES_AND_A_BRIDGE, 20.0),
];

static ARCS: [Weighted<Arc>; 2] = [share(Arc::RisingInSteps, 60.0), share(Arc::OneLongClimb, 40.0)];

/// The drummer: a side stick with the hats in quarters, then the snare with the hats in eighths, then the template's
/// pushing kick, then the hats half open over it.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: KitPieceKind::SideStick,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, P, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, P, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
    ],
    enters: [1, 4, 7, 9],
    feel: DrumFeel::SnareBehind,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

/// The guitarist: one chord rung, then the template's chops on two and four, then chops with a pickup, then
/// half-note strums. The retired soul rhythm player's second level.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [Some(ONE_STRUM), Some(CHOPS_TWO_FOUR), Some(CHOPS_WITH_PICKUP), Some(HALF_STRUMS)],
    spread: 12,
    loose_timing: 8,
};

static PLAYERS: [MemberStyle; 5] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 7, 10],
        accompaniment: BarRouting::Guitar(&GUITAR_STROKES),
    },
    MemberStyle {
        job: Job::Color,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ORGAN,
        musician: BACKING_ORGAN,
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HALVES),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Color,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        musician: HORN_SECTION,
        player_type: MemberType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&HORN_STAB_ON_ONE),
            Some(&HORN_ANSWER_LATE),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [4, 5, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SOLO_ORGAN,
        musician: LEAD_ORGAN,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_FALLING)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: MemberType::LeavesMostOut,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&SPARSE_SYNCOPATED),
            Some(&ROOT_WITH_THE_KICK),
            Some(&ROOT_QUARTERS),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: BarRouting::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Weighted<SongKind>; 1] = [share(SongKind::VerseWithRefrain, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::HookAnswerHookClose, 100.0)];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub(crate) static SOUTHERN_SOUL_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: SOUTHERN_SOUL,
    tempo: TempoLimits { slowest: 96, fastest: 112 },
    keys: WeightedChoices::new(&HORN_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    kinds: WeightedChoices::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: WeightedChoices::new(&CHORUS_PLANS),
    refrain_plans: WeightedChoices::new(&REFRAIN_PLANS),
    verse_plans: WeightedChoices::new(&VERSE_PLANS),
    thread: HookBorrowing::RhythmEcho,
    pre_chorus_tune: Some(&FUNK_AND_SOUL),
    contrast: ContrastStrengths {
        height: Strength::Slight,
        busyness: Strength::Slight,
        long_notes: Strength::Clear,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Soul,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 3,
        verse: 3,
        pre_chorus: 4,
        chorus: 5,
        bridge: 5,
        solo: 6,
        ending: 7,
        peak: 9,
    },
    arcs: WeightedChoices::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
