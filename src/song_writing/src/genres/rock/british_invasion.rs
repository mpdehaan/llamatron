// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! British invasion, as rough presets read from the retired rock template's row: a strummed guitar, a tambourine on
//! two and four, the kick on one, three and the and of three, roots and fifths on the bass, harmony voices in the
//! chorus and a guitar solo, at 126 to 150 beats a minute, in major keys with the flat seventh borrowed. The research
//! note (genres/ROCK.md) says only tight songs, sung harmonies and chords richer than three; every state, share and
//! the minor key's absence are judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{BRITISH_INVASION, ROCK};
use llamatron_music_theory::numeral::{KeyScale, FLAT_VII, I, II, III, IV, V, VI};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{BarRouting, GuitarStyle, KeysBandStyle, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::strokes::{DOWN_UP_EIGHTHS, FOLK_STRUM, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, ROOT_FIFTH_TO_OCTAVE, ROOT_HELD, TRIAD_HELD,
    TRIAD_QUARTERS,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::VERSE_DEPARTURE;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::VerseLink;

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

static VERSE: [Weighted<ChordLoop>; 5] = [
    share(&[I, IV, I, V], 25.0),
    share(&[I, VI, IV, V], 25.0),
    share(&[I, FLAT_VII, IV, I], 20.0),
    share(&[I, III, IV, V], 15.0),
    share(&[I, IV, I, IV], 15.0),
];

static PRE_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[IV, IV, V, V], 60.0), share(&[II, II, V, V], 40.0)];

static CHORUS: [Weighted<ChordLoop>; 4] = [
    share(&[IV, V, I, I], 30.0),
    share(&[IV, V, I, VI], 30.0),
    share(&[IV, I, V, I], 25.0),
    share(&[IV, I, IV, V], 15.0),
];

static BRIDGE: [Weighted<ChordLoop>; 3] = [
    share(&[IV, IV, V, V], 40.0),
    share(&[II, V, II, V], 30.0),
    share(&[FLAT_VII, IV, FLAT_VII, V], 30.0),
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

/// The retired template's two forms with a chorus; its forms built on a middle eight, with no chorus, are refrain
/// forms the wizard cannot write yet.
static WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 10] = [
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

static SHORT: [FormSection; 6] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] = [share(&WITH_A_BRIDGE_AND_A_SOLO, 70.0), share(&SHORT, 30.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 70.0), share(EnergyCurve::HighEnergyChoruses, 30.0)];

/// The drummer: the hats in quarters, then the half-open hat in eighths accented on every beat over the kick on one,
/// the "and" of two, three and its "and" (the drumming styles' British beat, after Hurry, Phillips and Richards 2001:
/// a driving emphasis on all the beats), then the tambourine joining, then harder. General MIDI has no half-open hat:
/// the open hat stands for it.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, S, N, N, N, S, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, L, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, S, L, S, L, S, L, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, L, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, S, L, S, L, S, L, S],
            others: &[(KitPieceKind::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, L, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, S, L, S, L, S, L, S],
            others: &[(KitPieceKind::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
    ],
    enters: [1, 4, 6, 9],
    gives_way: GivingWay::None,
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::WithSteadyTambourine,
};

/// The strummed guitar: half-note strums, then downstrokes on the beat, then the template's strum, then down and up
/// on every eighth. The spread and looseness are the retired rock rhythm player's second level.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(HALF_STRUMS), Some(QUARTER_DOWNS), Some(FOLK_STRUM), Some(DOWN_UP_EIGHTHS)],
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

static PLAYERS: [MemberStyle; 4] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: LEAD_GUITAR,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        gives_way: GivingWay::None,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, Some(&TRIAD_HELD), Some(&TRIAD_QUARTERS), Some(&HIGH_TRIAD_HELD)],
        enters: [5, 6, 8, 10],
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
        ways: [Some(&ROOT_HELD), Some(&ROOT_HELD), Some(&ROOT_HELD), Some(&ROOT_FIFTH_TO_OCTAVE)],
        enters: [1, 5, 7, 10],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] =
    [share(SongType::VerseAndRefrain, 60.0), share(SongType::ContrastingVerseAndChorus, 40.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Abab, 50.0),
    share(PhraseStructure::Abac, 30.0),
    share(PhraseStructure::Aaba, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static BRITISH_INVASION_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: BRITISH_INVASION,
    tempo: TempoLimits { slowest: 126, fastest: 150 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::Mixed,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SharedRhythm,
    pre_chorus_tune: Some(&VERSE_DEPARTURE),
    contrast: ContrastStrengths {
        register: Strength::Low,
        note_density: Strength::Low,
        sustained_notes: Strength::Low,
        instrumentation: Strength::Low,
    },
    pre_chorus_share: PreChorusShare::Rare,
    grid: RhythmGrid::Eighths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 4,
        verse: 5,
        pre_chorus: 6,
        chorus: 7,
        bridge: 5,
        solo: 7,
        ending: 8,
        peak: 8,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: CLEAN_GUITAR,
};
