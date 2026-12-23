// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Slow blues, as rough presets read from the retired blues template's row: twelve-bar choruses, a piano striking the
//! chords on every eighth, a lead guitar answering and taking the solos, the bass walking slowly, the drums moving to
//! the ride with a rim click, at 54 to 70 beats a minute, in major keys. The research note (genres/BLUES.md) gives
//! twelve-eight time, room for long answers and the drums on the ride with soft ghost notes. The band and the drums
//! play on triplets, the template's eighths placed long and short; the riding cymbal plays three to a beat. Every
//! state and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{BLUES, SLOW_BLUES};
use llamatron_music_theory::numeral::KeyScale;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
};

use crate::band::{BarRouting, KeysBandStyle, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::blues::{APPROACH, BRIDGE, PRE_CHORUS, SLOW_CHANGE, TWELVE_BAR};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_FALLING, ANSWER_RISING, HIGH_TRIAD_EIGHTHS, ROOT_AND_FIFTH_HALVES,
    ROOT_HELD, SLOW_WALK, TRIAD_EIGHTHS, TRIAD_HELD,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{G, L, N, P, S};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const PIANO: i64 = 1;
const LEAD_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const PIANO_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

static CHORUSES: [Weighted<ChordLoop>; 2] = [share(SLOW_CHANGE, 65.0), share(TWELVE_BAR, 35.0)];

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
static ONE_SOLO: [FormSection; 6] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static TWO_SOLOS_TOGETHER: [FormSection; 7] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] = [share(&ONE_SOLO, 50.0), share(&TWO_SOLOS_TOGETHER, 50.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::GradualBuild, 55.0), share(EnergyCurve::SteppedRise, 45.0)];

/// The drummer: the template's slow and sparse bar, then its slow twelve-eight with the hats three to a beat on the
/// triplets (WIZ-26.18), then the ride three to a beat with a rim click and ghost notes, then the ride with the snare
/// struck.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[P, N, P, N, P, N, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, N, N, S],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, S, P, S, S, L, S, S, P, S, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, N],
            backbeat: KitPieceKind::SideStick,
            backbeat_beats: &[N, G, L, N, N, G, L, N],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, S, P, S, S, L, S, S, P, S, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, S, L, N, N, S],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, G, L, N, N, G, L, G],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, P, P, L, P, P, L, P, P, L, P, P],
            others: &[],
        },
    ],
    enters: [1, 3, 5, 8],
    gives_way: GivingWay::None,
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The piano: a chord held while light, then quarter-note chords over the low root on one and three (catalog 12),
/// then the chords in eighths as written.
static PIANO_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, Some(AccompanimentStyle::QuarterNoteChords), None, None] };

/// The bass: the slow walk as written, then a walking line into each next root at the fullest.
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, None, None, Some(AccompanimentStyle::WalkingBass)] };

static PLAYERS: [MemberStyle; 3] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: PIANO_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_EIGHTHS),
            Some(&HIGH_TRIAD_EIGHTHS),
        ],
        enters: [1, 3, 5, 8],
        accompaniment: BarRouting::KeysBand(&PIANO_FIGURES),
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_FALLING), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        ways: [Some(&ROOT_HELD), Some(&ROOT_AND_FIFTH_HALVES), Some(&SLOW_WALK), Some(&ROOT_HELD)],
        enters: [1, 3, 5, 8],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 1] = [share(SongType::TwelveBar, 100.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 1] = [share(PhraseStructure::Aaba, 100.0)];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static SLOW_BLUES_PRESETS: Subgenre = Subgenre {
    genre: BLUES,
    name: SLOW_BLUES,
    tempo: TempoLimits { slowest: 54, fastest: 70 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::PhraseBased,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SimplifiedHook,
    pre_chorus_tune: None,
    contrast: ContrastStrengths {
        register: Strength::None,
        note_density: Strength::None,
        sustained_notes: Strength::None,
        instrumentation: Strength::Low,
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
        intro: 3,
        verse: 3,
        pre_chorus: 4,
        chorus: 3,
        bridge: 4,
        solo: 5,
        ending: 7,
        peak: 9,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
