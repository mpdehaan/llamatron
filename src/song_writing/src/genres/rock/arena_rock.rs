// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arena rock: a big chorus built to be sung back, over distorted power chords that are palm-muted in the verse and
//! ring open in the chorus, an organ filling the middle once the song lifts, a bass locked to the kick and then
//! pumping eighths, a melodic guitar solo, backing voices only at the peak, and a pre-chorus that climbs into each
//! chorus, at 110 to 145 beats a minute, in a major key three songs in four. Every list is a recipe from the subgenre
//! research note (genres/ROCK.md, "Arena Rock"), its shares and its tempo band judgment until measured.

use llamatron_model::file::constants::file_format::{AccompanimentStyle, StrokeWords};
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_model::values::tables::note::NoteName;
use llamatron_music_theory::numeral::{KeyScale, FLAT_VI, FLAT_VII, I, II, III, IV, V, VI, VII};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
    MSG_WIZARD_VOICES_TRACK,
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
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, POWER_RINGING, ROOT_EIGHTHS_TO_OCTAVE,
    ROOT_HELD, ROOT_WITH_THE_KICK, TRIAD_HELD,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::ROCK_ANTHEM;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the band, counted from 1.
const DISTORTION_GUITAR: i64 = 31;
const OVERDRIVEN_GUITAR: i64 = 30;
const ROCK_ORGAN: i64 = 19;
const VOICE_OOHS: i64 = 54;
const PICKED_BASS: i64 = 35;
/// The octaves each player's ways are written in, as llamatron counts octaves: the power chords low, the organ
/// and the voices in the middle, the lead above the tune's peak, the bass at the bottom.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static KEYS: [Weighted<&str>; 5] = [
    Weighted { value: NoteName::E, weight: 30.0 },
    Weighted { value: NoteName::A, weight: 25.0 },
    Weighted { value: NoteName::D, weight: 20.0 },
    Weighted { value: NoteName::G, weight: 15.0 },
    Weighted { value: NoteName::C, weight: 10.0 },
];

static MAJOR_VERSE: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[I, FLAT_VII, IV, I], weight: 30.0 },
    Weighted { value: &[I, V, VI, IV], weight: 20.0 },
    Weighted { value: &[VI, IV, I, V], weight: 25.0 },
    Weighted { value: &[I, IV, VI, V], weight: 25.0 },
];

static MAJOR_PRE_CHORUS: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[IV, V, IV, V], weight: 35.0 },
    Weighted { value: &[II, II, V, V], weight: 20.0 },
    Weighted { value: &[VI, IV, V, V], weight: 25.0 },
    Weighted { value: &[IV, IV, V, V], weight: 20.0 },
];

static MAJOR_CHORUS: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[I, V, VI, IV], weight: 30.0 },
    Weighted { value: &[I, FLAT_VII, IV, I], weight: 25.0 },
    Weighted { value: &[IV, I, V, VI], weight: 20.0 },
    Weighted { value: &[I, IV, VI, V], weight: 25.0 },
];

static MAJOR_BRIDGE: [Weighted<ChordLoop>; 3] = [
    Weighted { value: &[VI, IV, I, V], weight: 35.0 },
    Weighted { value: &[FLAT_VI, FLAT_VII, I, I], weight: 30.0 },
    Weighted { value: &[VI, V, IV, V], weight: 35.0 },
];

/// In a minor key every numeral is the minor scale's own chord: VI and VII are the major chords a step and a
/// half and a whole step under the home chord.
static MINOR_VERSE: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[I, VI, VII, I], weight: 35.0 },
    Weighted { value: &[I, VII, VI, VII], weight: 25.0 },
    Weighted { value: &[VI, VII, I, I], weight: 20.0 },
    Weighted { value: &[I, IV, VI, VII], weight: 20.0 },
];

static MINOR_PRE_CHORUS: [Weighted<ChordLoop>; 3] = [
    Weighted { value: &[VI, VII, VI, VII], weight: 40.0 },
    Weighted { value: &[IV, IV, VII, VII], weight: 30.0 },
    Weighted { value: &[IV, VI, VII, VII], weight: 30.0 },
];

static MINOR_CHORUS: [Weighted<ChordLoop>; 3] = [
    Weighted { value: &[I, VII, VI, VII], weight: 30.0 },
    Weighted { value: &[VI, VII, I, I], weight: 30.0 },
    Weighted { value: &[I, VI, III, VII], weight: 40.0 },
];

static MINOR_BRIDGE: [Weighted<ChordLoop>; 2] = [
    Weighted { value: &[IV, VI, VII, VII], weight: 50.0 },
    Weighted { value: &[VI, III, VII, VII], weight: 50.0 },
];

static HARMONY: [Weighted<ScaleHarmony>; 2] = [
    Weighted {
        value: ScaleHarmony {
            scale: KeyScale::Major,
            verse: WeightedChoices::new(&MAJOR_VERSE),
            pre_chorus: WeightedChoices::new(&MAJOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MAJOR_CHORUS),
            bridge: WeightedChoices::new(&MAJOR_BRIDGE),
            approach: V,
        },
        weight: 75.0,
    },
    Weighted {
        value: ScaleHarmony {
            scale: KeyScale::Minor,
            verse: WeightedChoices::new(&MINOR_VERSE),
            pre_chorus: WeightedChoices::new(&MINOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MINOR_CHORUS),
            bridge: WeightedChoices::new(&MINOR_BRIDGE),
            approach: VII,
        },
        weight: 25.0,
    },
];

/// The intro states the hook; a pre-chorus climbs into each chorus; the middle is a solo or a bridge; the last
/// chorus is doubled; the ending holds the last chord.
static WITH_A_SOLO: [FormSection; 11] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 11] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITHOUT_A_PRE_CHORUS: [FormSection; 9] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    Weighted { value: &WITH_A_SOLO, weight: 40.0 },
    Weighted { value: &WITH_A_BRIDGE, weight: 35.0 },
    Weighted { value: &WITHOUT_A_PRE_CHORUS, weight: 25.0 },
];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 3] = [
    Weighted { value: EnergyCurve::SteppedRise, weight: 60.0 },
    Weighted { value: EnergyCurve::HighEnergyChoruses, weight: 25.0 },
    Weighted { value: EnergyCurve::GradualBuild, weight: 15.0 },
];

/// The drummer: the hats closed in quarters, then in eighths, then the ride, then the hats half open on every beat;
/// the snare loud on two and four from the verse on; the kick pushing more as the song lifts.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, S, N, N, N, S, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[P, N, S, N, P, N, S, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, P, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, P, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, P, N, P],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
    ],
    enters: [1, 3, 6, 8],
    gives_way: GivingWay::None,
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist's strokes over the held power chord: one chord rung through the bar; palm-muted eighths, the first
/// struck open; downstrokes on every beat, ringing; and the chord pushed ahead of three, ringing.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some([
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
        ]),
        Some([
            StrokeWords::DOWN,
            StrokeWords::MUTE,
            StrokeWords::MUTE,
            StrokeWords::MUTE,
            StrokeWords::MUTE,
            StrokeWords::MUTE,
            StrokeWords::MUTE,
            StrokeWords::MUTE,
        ]),
        Some([
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
        ]),
        Some([
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
            StrokeWords::NOTHING,
            StrokeWords::DOWN,
            StrokeWords::NOTHING,
        ]),
    ],
    spread: 2,
    loose_timing: 6,
};

/// The organ: out in the verses and the bridge, a pad held in the intro, quarter-note chords in the pre-chorus, short
/// beat chords in the choruses, the solo and the ending, and hammered eighths at the peak (catalog: 12 and 13).
static ORGAN_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::QuarterNoteChords),
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::HammeredEighths),
    ],
};

/// The bass: pumping eighths that lead into each next root once the song is strong (catalog 30).
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, None, Some(AccompanimentStyle::PumpingEighths), None] };

static PLAYERS: [MemberStyle; 5] = [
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
        enters: [1, 3, 6, 8],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ROCK_ORGAN,
        gives_way: GivingWay::None,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [5, 6, 7, 9],
        accompaniment: BarRouting::KeysBand(&ORGAN_FIGURES),
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: OVERDRIVEN_GUITAR,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [7, 7, 8, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICE_OOHS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, None, None, Some(&HIGH_TRIAD_HELD)],
        enters: [9, 9, 9, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: PICKED_BASS,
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
        enters: [1, 3, 6, 8],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] = [
    share(SongType::ContrastingVerseAndChorus, 60.0),
    share(SongType::VerseAndChorusOneProgression, 40.0),
];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Aaab, 50.0),
    share(PhraseStructure::Aaaa, 30.0),
    share(PhraseStructure::Aaba, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 2] =
    [share(PhraseStructure::VerseAbab, 60.0), share(PhraseStructure::VerseAaaaVariedEnding, 40.0)];

pub(crate) static ARENA_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ARENA_ROCK,
    tempo: TempoLimits { slowest: 110, fastest: 145 },
    keys: WeightedChoices::new(&KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::Mixed,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::Nothing,
    pre_chorus_tune: Some(&ROCK_ANTHEM),
    contrast: ContrastStrengths {
        register: Strength::High,
        note_density: Strength::Medium,
        sustained_notes: Strength::High,
        instrumentation: Strength::Medium,
    },
    pre_chorus_share: PreChorusShare::Usual,
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 5,
        verse: 4,
        pre_chorus: 6,
        chorus: 7,
        bridge: 4,
        solo: 8,
        ending: 7,
        peak: 10,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: OVERDRIVEN_GUITAR,
};
