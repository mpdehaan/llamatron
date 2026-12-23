// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Rock and roll, as rough presets read from the retired rock template's row: twelve-bar choruses, a walking boogie
//! on the bass, a piano pounding eighths, an overdriven guitar chugging on power chords, the ride in eighths and a
//! saxophone answering and taking the solo, at 150 to 180 beats a minute, in major keys. The research note
//! (genres/ROCK.md) gives twelve-bar or three-chord songs, fast, a shuffle or straight eighths, a fill in and a hard
//! stop. A twelve-bar section is a chorus, as blues players count one time through the twelve bars; the shuffle and
//! the boogie guitar's sixth are not written yet. Every state and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{ROCK, ROCK_AND_ROLL};
use llamatron_music_theory::numeral::{KeyScale, I, IV, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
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
use crate::genres::strokes::{BOOGIE_CHUG, EIGHTH_DOWNS, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, BOOGIE_UP_AND_BACK, BOOGIE_WALK, HIGH_TRIAD_EIGHTHS,
    POWER_RINGING, ROOT_HELD, ROOT_WITH_THE_KICK, TRIAD_HALVES, TRIAD_HELD,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const OVERDRIVEN_GUITAR: i64 = 30;
const PIANO: i64 = 1;
const SAXOPHONE: i64 = 67;
const FINGERED_BASS: i64 = 34;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const PIANO_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

/// The twelve bars, the turn back to the five chord in the last bar.
const TWELVE_BAR: ChordLoop = &[I, I, I, I, IV, IV, I, I, V, IV, I, V];

/// The retired template's "twelve bar", "three chord", "one and four" and "four to one".
static VERSE: [Weighted<ChordLoop>; 4] = [
    share(TWELVE_BAR, 55.0),
    share(&[I, IV, I, V], 25.0),
    share(&[I, IV, I, IV], 10.0),
    share(&[IV, I, V, I], 10.0),
];

static PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static CHORUS: [Weighted<ChordLoop>; 2] = [share(TWELVE_BAR, 65.0), share(&[I, IV, I, V], 35.0)];

static BRIDGE: [Weighted<ChordLoop>; 2] =
    [share(&[IV, IV, I, I, IV, IV, V, V], 60.0), share(&[IV, I, IV, V], 40.0)];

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

/// The retired template's forms, each twelve-bar verse written as a twelve-bar chorus and each solo twelve bars.
static CHORUSES_IN_A_ROW: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static WITH_A_VERSE: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Verse, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] =
    [share(&CHORUSES_IN_A_ROW, 45.0), share(&WITH_A_BRIDGE, 30.0), share(&WITH_A_VERSE, 25.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 60.0), share(EnergyCurve::Steady, 40.0)];

/// The drummer: the hats in quarters, then the ride in eighths over a soft kick on every beat with the hat pedal
/// closing on two and four (the drumming styles' early rock and roll), then the hats half open, then the ride with
/// the snare on every beat.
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
            kick: &[S, N, S, N, S, N, S, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[(KitPieceKind::PedalHat, &[N, N, P, N, N, N, P, N])],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[S, N, L, N, S, N, L, N],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, P, L, P, L, P, L, P],
            others: &[],
        },
    ],
    enters: [1, 4, 7, 9],
    gives_way: GivingWay::None,
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist over held power chords: half-note strums, then downstrokes on the beat, then the shuffle's chug,
/// then downstrokes on every eighth.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(HALF_STRUMS), Some(QUARTER_DOWNS), Some(BOOGIE_CHUG), Some(EIGHTH_DOWNS)],
    spread: 14,
    loose_timing: 6,
};

/// The piano: half-note chords as written while light, then short beat chords on the beats, then hammered eighths, then
/// the hammered chord an octave up as written (catalog 13).
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::HammeredEighths),
        None,
    ],
};

/// The bass: the two-feel of early rock and roll while light, root and fifth with a pickup into the next root
/// (catalog 29); the boogie lines as written above it.
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [Some(AccompanimentStyle::TwoFeel), None, None, None] };

static PLAYERS: [MemberStyle; 4] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: OVERDRIVEN_GUITAR,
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
        role: PlayerRole::Texture,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: PIANO_OCTAVE,
        ways: [
            Some(&TRIAD_HALVES),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&HIGH_TRIAD_EIGHTHS),
        ],
        enters: [1, 6, 8, 10],
        accompaniment: BarRouting::KeysBand(&PIANO_FIGURES),
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::ShowsOff,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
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
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_WITH_THE_KICK),
            Some(&BOOGIE_WALK),
            Some(&BOOGIE_UP_AND_BACK),
        ],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] =
    [share(SongType::TwelveBar, 60.0), share(SongType::VerseAndRefrain, 40.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 1] = [share(PhraseStructure::Aaba, 100.0)];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 2] =
    [share(TwelveBarForm::SungLines, 60.0), share(TwelveBarForm::StopTimeRefrain, 40.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static ROCK_AND_ROLL_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ROCK_AND_ROLL,
    tempo: TempoLimits { slowest: 150, fastest: 180 },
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
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::Never,
    swing: Swing::Eighths(56),
    solo: SoloStyle::Rock,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 6,
        verse: 7,
        pre_chorus: 7,
        chorus: 7,
        bridge: 7,
        solo: 9,
        ending: 8,
        peak: 9,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: OVERDRIVEN_GUITAR,
};
