// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Big studio, as rough presets read from the retired sixties pop template's row: a strummed guitar and a piano
//! doubling each other, strings holding the chords, a saxophone answering and taking the solo, block harmony voices,
//! roots and fifths on the bass, the baion beat with a tambourine on every eighth growing into a huge backbeat, at
//! 104 to 120 beats a minute, in major keys on the doo-wop and circle progressions. The research note
//! (genres/SIXTIES_POP.md) gives many players doubling each other into one thick sound, castanets and tambourine,
//! and a huge backbeat; the castanets are not in the kit yet. Every state and share is judgment.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::generators::constants::generators::{
    ANSWERING_PLAYER, BACKING_PIANO, BACKUP_SINGERS, BASSIST, RHYTHM_GUITARIST, STRING_SECTION,
};
use llamatron_model::schema::tables::constants::genres::{BIG_STUDIO, POP};
use llamatron_music_theory::numeral::{KeyScale, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_PIANO_TRACK,
    MSG_WIZARD_STRINGS_TRACK, MSG_WIZARD_VOICES_TRACK,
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
use crate::genres::keys::PIANO_KEYS;
use crate::genres::pop::{
    CIRCLE_BRIDGE, CIRCLE_CHORUS, CIRCLE_VERSE, DOO_WOP_BRIDGE, DOO_WOP_CHORUS, DOO_WOP_VERSE,
    PRE_CHORUS, THREE_CHORD_BRIDGE, THREE_CHORD_CHORUS, THREE_CHORD_VERSE,
};
use crate::genres::strokes::{DOWN_UP_EIGHTHS, FOLK_STRUM, HALF_STRUMS, QUARTER_DOWNS};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_EIGHTHS, HIGH_TRIAD_HELD, ROOT_AND_FIFTH,
    ROOT_AND_FIFTH_SPACED, ROOT_FIFTH_TO_OCTAVE, ROOT_HELD, TRIAD_HALVES, TRIAD_HELD,
    TRIAD_QUARTERS,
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
const PIANO: i64 = 1;
const STRINGS: i64 = 49;
const SAXOPHONE: i64 = 67;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 3;
const PIANO_OCTAVE: i64 = 4;
const STRINGS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static VERSE: [Weighted<ChordLoop>; 3] =
    [share(DOO_WOP_VERSE, 50.0), share(THREE_CHORD_VERSE, 25.0), share(CIRCLE_VERSE, 25.0)];

static CHORUS: [Weighted<ChordLoop>; 3] =
    [share(DOO_WOP_CHORUS, 50.0), share(THREE_CHORD_CHORUS, 25.0), share(CIRCLE_CHORUS, 25.0)];

static BRIDGE: [Weighted<ChordLoop>; 3] =
    [share(DOO_WOP_BRIDGE, 50.0), share(THREE_CHORD_BRIDGE, 25.0), share(CIRCLE_BRIDGE, 25.0)];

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
static TWO_VERSES_FIRST_AND_A_BREAK: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 10] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static SHORT: [FormSection; 7] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] =
    [share(&TWO_VERSES_FIRST_AND_A_BREAK, 50.0), share(&WITH_A_BRIDGE, 30.0), share(&SHORT, 20.0)];

static ARCS: [Weighted<Arc>; 2] = [share(Arc::RisingInSteps, 55.0), share(Arc::OneLongClimb, 45.0)];

/// The drummer: the template's baion, the snare on four alone and the hats in quarters, then the hats in eighths,
/// then the tambourine on every eighth, then the snare on two and four as well, a huge backbeat.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: KitPieceKind::SideStick,
            backbeat_beats: &[N, N, N, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[
                (KitPieceKind::Tambourine, &[N, N, N, N, N, N, L, N]),
                (KitPieceKind::Clap, &[N, N, N, N, N, N, L, N]),
            ],
        },
        DrumBar {
            kick: &[L, N, N, L, L, N, N, N],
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

/// The piano: a chord held while light, then short beat chords, then hammered eighths, then the hammered chord an
/// octave up as written (catalog: sixties pop, 13 and block chords).
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        Some(AccompanimentStyle::ShortBeatChords),
        Some(AccompanimentStyle::HammeredEighths),
        None,
    ],
};

static PLAYERS: [MemberStyle; 6] = [
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: STEEL_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
    },
    MemberStyle {
        job: Job::Chords,
        track: MSG_WIZARD_PIANO_TRACK,
        sound: PIANO,
        musician: BACKING_PIANO,
        player_type: MemberType::Busy,
        octave: PIANO_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&HIGH_TRIAD_EIGHTHS)],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::KeysBand(&PIANO_FIGURES),
    },
    MemberStyle {
        job: Job::Color,
        track: MSG_WIZARD_STRINGS_TRACK,
        sound: STRINGS,
        musician: STRING_SECTION,
        player_type: MemberType::Anchors,
        octave: STRINGS_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HALVES),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [6, 6, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        musician: ANSWERING_PLAYER,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        job: Job::Voices,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        musician: BACKUP_SINGERS,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, Some(&TRIAD_HELD), Some(&TRIAD_QUARTERS), Some(&HIGH_TRIAD_HELD)],
        enters: [5, 5, 7, 9],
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
            Some(&ROOT_AND_FIFTH_SPACED),
            Some(&ROOT_AND_FIFTH),
            Some(&ROOT_FIFTH_TO_OCTAVE),
        ],
        enters: [1, 4, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Weighted<SongKind>; 2] =
    [share(SongKind::ContrastingVerseAndChorus, 60.0), share(SongKind::VerseWithRefrain, 40.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Weighted<LinePlan>; 3] = [
    share(LinePlan::HookEveryLine, 50.0),
    share(LinePlan::ThreeHooksAndATail, 30.0),
    share(LinePlan::HookAnswerHookClose, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Weighted<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub(crate) static BIG_STUDIO_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: BIG_STUDIO,
    tempo: TempoLimits { slowest: 104, fastest: 120 },
    keys: WeightedChoices::new(&PIANO_KEYS),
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
        long_notes: Strength::Strong,
        band: Strength::Strong,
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
        pre_chorus: 6,
        chorus: 8,
        bridge: 5,
        solo: 5,
        ending: 6,
        peak: 10,
    },
    arcs: WeightedChoices::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
