// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Hard rock, as rough presets read from the retired rock template's row: distorted power chords struck on one and
//! pushed on the and of two, then driven in eighths, half-open hats in quarters, the kick on one and the ands of two
//! and four, roots in eighths on the bass and a guitar solo, at 112 to 140 beats a minute, mostly in minor keys on the
//! riff's chords. The research note (genres/ROCK.md) gives the riff first, a heavy backbeat, big fills and a big
//! finish; the riff itself is not written yet. Every state and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{HARD_ROCK, ROCK};
use llamatron_music_theory::numeral::{KeyScale, FLAT_III, FLAT_VII, I, IV, V, VI, VII};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK,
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
use crate::genres::strokes::{EIGHTH_DOWNS, HELD_PUSH, ONE_STRUM, PALM_MUTED};
use crate::genres::ways::{
    ANSWER_FALLING, ANSWER_RISING, POWER_RINGING, ROOT_EIGHTHS_TO_OCTAVE, ROOT_HELD,
    ROOT_WITH_THE_KICK,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::RIFF_ROCK;
use crate::riff::{RiffKind, RiffStyle};
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const DISTORTION_GUITAR: i64 = 31;
const OVERDRIVEN_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "borrowed flat seven" and "flat three climb", in a major key.
static MAJOR_VERSE: [Weighted<ChordLoop>; 2] =
    [share(&[I, FLAT_VII, IV, I], 50.0), share(&[I, FLAT_III, IV, I], 50.0)];

static MAJOR_PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, FLAT_VII, FLAT_VII], 100.0)];

static MAJOR_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[IV, I, V, I], 50.0), share(&[I, FLAT_VII, IV, IV], 50.0)];

static MAJOR_BRIDGE: [Weighted<ChordLoop>; 2] =
    [share(&[FLAT_VII, IV, FLAT_VII, V], 50.0), share(&[V, IV, V, IV], 50.0)];

/// The retired template's "riff on one", eight bars on the home chord before the turn, and its "minor fall".
static MINOR_VERSE: [Weighted<ChordLoop>; 2] =
    [share(&[I, I, I, I, VI, VII, I, I], 60.0), share(&[I, VII, VI, VII], 40.0)];

static MINOR_PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[VI, VI, VII, VII], 100.0)];

static MINOR_CHORUS: [Weighted<ChordLoop>; 2] =
    [share(&[I, VI, VII, I], 60.0), share(&[VI, VII, I, I], 40.0)];

static MINOR_BRIDGE: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, VI, VII], 100.0)];

static HARMONY: [Weighted<ScaleHarmony>; 2] = [
    share(
        ScaleHarmony {
            scale: KeyScale::Minor,
            verse: WeightedChoices::new(&MINOR_VERSE),
            pre_chorus: WeightedChoices::new(&MINOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MINOR_CHORUS),
            bridge: WeightedChoices::new(&MINOR_BRIDGE),
            approach: VII,
        },
        55.0,
    ),
    share(
        ScaleHarmony {
            scale: KeyScale::Major,
            verse: WeightedChoices::new(&MAJOR_VERSE),
            pre_chorus: WeightedChoices::new(&MAJOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MAJOR_CHORUS),
            bridge: WeightedChoices::new(&MAJOR_BRIDGE),
            approach: V,
        },
        45.0,
    ),
];

/// The retired template's forms, with its sixteen-bar verse and solo.
static WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_SOLO: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static LONG_WITH_TWO_SOLOS: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&WITH_A_BRIDGE_AND_A_SOLO, 45.0),
    share(&WITH_A_SOLO, 40.0),
    share(&LONG_WITH_TWO_SOLOS, 15.0),
];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 65.0), share(EnergyCurve::StrongOpening, 35.0)];

/// The heavy drummer: the closed hats in quarters, then the template's half-open hats in quarters and its kick, then
/// the hats half open in eighths, then the ride with the kick pushing more.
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
            kick: &[L, N, N, L, N, N, N, L],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, N, N, N, L],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, L],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
    ],
    enters: [1, 4, 7, 9],
    gives_way: GivingWay::None,
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist over held power chords: one chord rung, then the template's chord struck and pushed, then
/// palm-muted eighths, then open downstrokes on every eighth. The retired rock rhythm player's first level: tight.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(ONE_STRUM), Some(HELD_PUSH), Some(PALM_MUTED), Some(EIGHTH_DOWNS)],
    spread: 4,
    loose_timing: 0,
};

/// The bass: pumping eighths that lead into each next root once the song is strong (catalog 30).
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, None, Some(AccompanimentStyle::PumpingEighths), None] };

static PLAYERS: [MemberStyle; 3] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: DISTORTION_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: OVERDRIVEN_GUITAR,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::ShowsOff,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_FALLING), Some(&ANSWER_RISING)],
        enters: [1, 3, 7, 9],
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
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_WITH_THE_KICK),
            Some(&ROOT_HELD),
            Some(&ROOT_EIGHTHS_TO_OCTAVE),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] = [
    share(SongType::VerseAndChorusOneProgression, 60.0),
    share(SongType::ContrastingVerseAndChorus, 40.0),
];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Chant, 50.0),
    share(PhraseStructure::Aaab, 30.0),
    share(PhraseStructure::Aaba, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAaaaVariedEnding, 100.0)];

pub(crate) static HARD_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: HARD_ROCK,
    tempo: TempoLimits { slowest: 112, fastest: 140 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::PhraseBased,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SimplifiedHook,
    pre_chorus_tune: Some(&RIFF_ROCK),
    contrast: ContrastStrengths {
        register: Strength::Medium,
        note_density: Strength::Medium,
        sustained_notes: Strength::Low,
        instrumentation: Strength::Low,
    },
    pre_chorus_share: PreChorusShare::Sometimes,
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: Some(RiffStyle { role: PlayerRole::Chords, kind: RiffKind::GuitarRiff }),
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 6,
        verse: 6,
        pre_chorus: 7,
        chorus: 8,
        bridge: 5,
        solo: 9,
        ending: 8,
        peak: 10,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
