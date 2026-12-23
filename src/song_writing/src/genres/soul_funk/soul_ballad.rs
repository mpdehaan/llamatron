// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Soul ballad, as rough presets read from the retired soul and funk template's row: a guitar picking the chord's
//! strings, an organ holding the chords, horns swelling once the song lifts, a saxophone answering and taking the
//! solo, backing voices on held vowels, roots with a climb on the bass, slow drums, at 54 to 68 beats a minute, in
//! major keys on the doo-wop and circle progressions. The research note (genres/SOUL_FUNK.md) gives keys first,
//! twelve-eight or slow four, the band swelling at the chorus. The band and the drums play on triplets, the drums in
//! twelve-eight (the drumming styles' soul ballad); its verse ends on the hook, and until the wizard writes refrain forms
//! each such verse is written as a verse and a four-bar chorus that holds the refrain. Every state and share is
//! judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{FUNK_GENRE, SOUL_BALLAD};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_ORGAN_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{
    hit, BarRouting, GuitarStyle, HitTone, KeysBandStyle, MemberStyle, MemberType, PlayerRole, Way,
};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::soul_funk::{
    CIRCLE, CIRCLE_BRIDGE, DOO_WOP, DOO_WOP_BRIDGE, PRE_CHORUS, STEPPING_UP, STEPPING_UP_BRIDGE,
    THREE_CHORD, THREE_CHORD_BRIDGE,
};
use crate::genres::strokes::{ARPEGGIO_UP_DOWN, FOLK_STRUM, HALF_STRUMS, PICKED_HALVES};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, EIGHTH, FOUR, FOUR_AND, HALF, HIGH_TRIAD_HELD, ONE, QUARTER,
    ROOT_AND_FIFTH_HALVES, ROOT_HELD, ROOT_QUARTERS, THREE, TRIAD_HALVES, TRIAD_HELD,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::BALLAD;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{Touch, G, L, N, P, S};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const GUITAR: i64 = 28;
const ORGAN: i64 = 17;
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;
/// The bars of the chorus that holds a verse's refrain.
const REFRAIN_BARS: usize = 4;

/// The root held, struck again on three, then the third and the fifth climbing into the next bar: the retired
/// template's "roots with a climb".
static ROOT_CLIMB: Way = Way {
    hits: &[
        hit(ONE, HALF, HitTone::Root, Touch::Accent),
        hit(THREE, QUARTER, HitTone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Third, Touch::Soft),
        hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Plain),
    ],
};

static VERSE: [Weighted<ChordLoop>; 4] =
    [share(DOO_WOP, 40.0), share(CIRCLE, 25.0), share(THREE_CHORD, 20.0), share(STEPPING_UP, 15.0)];

static BRIDGE: [Weighted<ChordLoop>; 4] = [
    share(DOO_WOP_BRIDGE, 40.0),
    share(CIRCLE_BRIDGE, 25.0),
    share(THREE_CHORD_BRIDGE, 20.0),
    share(STEPPING_UP_BRIDGE, 15.0),
];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&VERSE),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&VERSE),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's forms, each verse followed by its refrain.
static VERSES_AND_A_BRIDGE_TWICE: [FormSection; 12] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Ending, 2),
];

static WITH_A_SOLO: [FormSection; 13] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Solo, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, REFRAIN_BARS),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] =
    [share(&VERSES_AND_A_BRIDGE_TWICE, 60.0), share(&WITH_A_SOLO, 40.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::GradualBuild, 60.0), share(EnergyCurve::SteppedRise, 40.0)];

/// The drummer, in twelve-eight on the triplets (the drumming styles' soul ballad): a side stick under the hats loud,
/// ghost, ghost; then the snare, the kick on triplets 0, 5 and 6; then the ride on all twelve, the kick adding 10;
/// then the ride with ghost notes on the snare.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[P, N, N, N, N, S, S, N, N, N, S, N],
            backbeat: KitPieceKind::SideStick,
            backbeat_beats: &[N, N, N, P, N, N, N, N, N, P, N, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[P, G, G, P, G, G, P, G, G, P, G, G],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, N, P, P, N, N, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, L, N, N, N, N, N, L, N, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, G, G, P, G, G, L, G, G, P, G, G],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, N, P, P, N, N, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, L, N, N, N, N, N, L, N, N],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, G, G, L, G, G, L, G, G, L, G, G],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, N, P, P, N, N, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, L, N, G, N, N, N, L, N, G],
            cymbal: KitPieceKind::Ride,
            cymbal_beats: &[L, S, S, L, S, S, L, S, S, L, S, S],
            others: &[],
        },
    ],
    enters: [1, 4, 7, 9],
    gives_way: GivingWay::Some,
    feel: DrumFeel::LaidBack,
    second_bar: &[],
    fills: FillStyle::OneBeatRest,
};

/// The guitarist: the strings picked a beat apart, then the template's picking up and down the chord, then
/// half-note strums, then the strum. The retired soul rhythm player's second level.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [Some(PICKED_HALVES), Some(ARPEGGIO_UP_DOWN), Some(HALF_STRUMS), Some(FOLK_STRUM)],
    spread: 12,
    loose_timing: 8,
};

/// The organ: a chord held, then half-note chords as written, then quarter-note chords, then the chord an octave up
/// held (catalog: soul ballad, 12).
static ORGAN_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, None, Some(AccompanimentStyle::QuarterNoteChords), None] };

static PLAYERS: [MemberStyle; 6] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 7, 10],
        accompaniment: BarRouting::Guitar(&GUITAR_STROKES),
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ORGAN,
        gives_way: GivingWay::None,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HALVES), Some(&TRIAD_HELD), Some(&HIGH_TRIAD_HELD)],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::KeysBand(&ORGAN_FIGURES),
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Short,
        player_type: MemberType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        ways: [None, Some(&TRIAD_HELD), Some(&TRIAD_HALVES), Some(&HIGH_TRIAD_HELD)],
        enters: [5, 5, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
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
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, Some(&TRIAD_HELD), Some(&TRIAD_HALVES), Some(&HIGH_TRIAD_HELD)],
        enters: [5, 5, 7, 9],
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
            Some(&ROOT_AND_FIFTH_HALVES),
            Some(&ROOT_CLIMB),
            Some(&ROOT_QUARTERS),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: BarRouting::AsWritten,
    },
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] =
    [share(SongType::VerseAndRefrain, 60.0), share(SongType::ContrastingVerseAndChorus, 40.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 2] =
    [share(PhraseStructure::Abac, 60.0), share(PhraseStructure::BuildToHook, 40.0)];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static SOUL_BALLAD_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: SOUL_BALLAD,
    tempo: TempoLimits { slowest: 54, fastest: 68 },
    keys: WeightedChoices::new(&PIANO_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::NoteByNote,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SharedRhythm,
    pre_chorus_tune: Some(&BALLAD),
    contrast: ContrastStrengths {
        register: Strength::High,
        note_density: Strength::Low,
        sustained_notes: Strength::High,
        instrumentation: Strength::High,
    },
    pre_chorus_share: PreChorusShare::Rare,
    grid: RhythmGrid::Triplets,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Ballad,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 2,
        verse: 2,
        pre_chorus: 4,
        chorus: 7,
        bridge: 5,
        solo: 6,
        ending: 7,
        peak: 9,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
