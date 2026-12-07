// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Baroque, as rough presets read from the retired sixties pop template's row: a harpsichord breaking the chords into
//! single notes, strings holding them, an oboe answering and taking the solo, block harmony voices, roots and fifths
//! falling on the bass, restrained drums on a side stick, at 92 to 108 beats a minute, in major keys three songs in
//! four and minor keys the rest, the whole song kept in a narrow range of Energy. The research note
//! (genres/SIXTIES_POP.md) says only harpsichord, strings or winds beside the band and lines that move like older
//! music. The template's verse ends on the hook: until the wizard writes refrain forms, each such verse is written as
//! a verse and a four-bar chorus that holds the refrain. Every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, I, IV, V, VI, VII};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{
    ANSWERING_PLAYER, BACKING_PIANO, BACKUP_SINGERS, BASSIST, STRING_SECTION,
};
use llamatron_names::genre_names::{BAROQUE, POP};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_HARPSICHORD_TRACK, MSG_WIZARD_LEAD_TRACK,
    MSG_WIZARD_STRINGS_TRACK, MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{hit, Accompaniment, Job, KeysBandStyle, PlayerStyle, PlayerType, Tone, Way};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::pop::{
    CIRCLE_BRIDGE, CIRCLE_CHORUS, CIRCLE_VERSE, DOO_WOP_BRIDGE, DOO_WOP_CHORUS, DOO_WOP_VERSE,
    FALLING_BASS_BRIDGE, FALLING_BASS_CHORUS, FALLING_BASS_VERSE, PRE_CHORUS,
};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_FALLING, FOUR, HIGH_TRIAD_HELD, LITTLE_RUN_UP, ONE, QUARTER,
    ROOT_AND_FIFTH, ROOT_AND_FIFTH_SPACED, ROOT_HELD, THREE, TRIAD_HALVES, TRIAD_HELD,
    TRIAD_QUARTERS, TWO, WALKING_DOWN,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::SIXTIES_POP;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{Touch, L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const HARPSICHORD: i64 = 7;
const STRINGS: i64 = 49;
const OBOE: i64 = 69;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const HARPSICHORD_OCTAVE: i64 = 4;
const STRINGS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;
/// The bars of the chorus that holds a verse's refrain.
const REFRAIN_BARS: usize = 4;

/// The chord broken into its root, fifth, octave and fifth, one a beat.
static BROKEN_QUARTERS: Way = Way {
    hits: &[
        hit(ONE, QUARTER, Tone::Root, Touch::Accent),
        hit(TWO, QUARTER, Tone::Fifth, Touch::Plain),
        hit(THREE, QUARTER, Tone::Octave, Touch::Plain),
        hit(FOUR, QUARTER, Tone::Fifth, Touch::Plain),
    ],
};

/// The harpsichord: the chord held while light, then broken in quarters as written, then the Alberti bass, then the
/// chord rising to the tenth and falling back (catalog: classical, Alberti, 149, 154).
static HARPSICHORD_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [
        None,
        None,
        Some(AccompanimentStyle::AlbertiBass),
        Some(AccompanimentStyle::ArpeggioUpAndDown),
    ],
};

static MAJOR_VERSE: [Share<ChordLoop>; 3] = [
    share(FALLING_BASS_VERSE, 55.0),
    share(CIRCLE_VERSE, 25.0),
    share(DOO_WOP_VERSE, 20.0),
];

static MAJOR_CHORUS: [Share<ChordLoop>; 3] = [
    share(FALLING_BASS_CHORUS, 55.0),
    share(CIRCLE_CHORUS, 25.0),
    share(DOO_WOP_CHORUS, 20.0),
];

static MAJOR_BRIDGE: [Share<ChordLoop>; 3] = [
    share(FALLING_BASS_BRIDGE, 55.0),
    share(CIRCLE_BRIDGE, 25.0),
    share(DOO_WOP_BRIDGE, 20.0),
];

/// The retired template's "minor with a fall".
static MINOR_VERSE: [Share<ChordLoop>; 1] = [share(&[I, VII, VI, V], 100.0)];

static MINOR_PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static MINOR_CHORUS: [Share<ChordLoop>; 1] = [share(&[VI, VII, I, I], 100.0)];

static MINOR_BRIDGE: [Share<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static HARMONY: [Share<ScaleHarmony>; 2] = [
    share(
        ScaleHarmony {
            scale: KeyScale::Major,
            verse: Shares::new(&MAJOR_VERSE),
            pre_chorus: Shares::new(&PRE_CHORUS),
            chorus: Shares::new(&MAJOR_CHORUS),
            bridge: Shares::new(&MAJOR_BRIDGE),
            approach: V,
        },
        75.0,
    ),
    share(
        ScaleHarmony {
            scale: KeyScale::Minor,
            verse: Shares::new(&MINOR_VERSE),
            pre_chorus: Shares::new(&MINOR_PRE_CHORUS),
            chorus: Shares::new(&MINOR_CHORUS),
            bridge: Shares::new(&MINOR_BRIDGE),
            approach: V,
        },
        25.0,
    ),
];

/// The retired template's "verses and a bridge twice", each verse followed by its refrain.
static VERSES_AND_A_BRIDGE_TWICE: [FormSection; 13] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::Chorus, REFRAIN_BARS),
    section(Part::Verse, 8),
    section(Part::Chorus, REFRAIN_BARS),
    section(Part::Bridge, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, REFRAIN_BARS),
    section(Part::Solo, 8),
    section(Part::Bridge, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, REFRAIN_BARS),
    section(Part::Ending, 2),
];

static WITH_A_CHORUS: [FormSection; 8] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, 8),
    section(Part::Solo, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static VERSES_AND_A_BRIDGE: [FormSection; 9] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::Chorus, REFRAIN_BARS),
    section(Part::Verse, 8),
    section(Part::Chorus, REFRAIN_BARS),
    section(Part::Bridge, 8),
    section(Part::Verse, 8),
    section(Part::Chorus, REFRAIN_BARS),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&VERSES_AND_A_BRIDGE_TWICE, 55.0),
    share(&WITH_A_CHORUS, 25.0),
    share(&VERSES_AND_A_BRIDGE, 20.0),
];

static ARCS: [Share<Arc>; 2] = [share(Arc::Level, 50.0), share(Arc::RisingInSteps, 50.0)];

/// The restrained drummer: the template's soft kick and side stick, the hats silent, then the hats in quarters, then
/// the snare and the hats in eighths, then the tambourine on two and four.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[S, N, N, N, S, N, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[N, N, N, N, N, N, N, N],
            others: &[],
        },
        DrumBar {
            kick: &[S, N, N, N, S, N, N, N],
            backbeat: Drum::SideStick,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[P, N, N, N, P, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, P, N, N, N, P, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[P, N, N, N, P, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[(Drum::Tambourine, &[N, N, L, N, N, N, L, N])],
        },
    ],
    enters: [1, 3, 5, 6],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::TambourineKeepsGoing,
};

static PLAYERS: [PlayerStyle; 5] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_HARPSICHORD_TRACK,
        sound: HARPSICHORD,
        musician: BACKING_PIANO,
        player_type: PlayerType::Busy,
        octave: HARPSICHORD_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&BROKEN_QUARTERS),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
        ],
        enters: [1, 3, 5, 6],
        accompaniment: Accompaniment::KeysBand(&HARPSICHORD_FIGURES),
    },
    PlayerStyle {
        job: Job::Color,
        track: MSG_WIZARD_STRINGS_TRACK,
        sound: STRINGS,
        musician: STRING_SECTION,
        player_type: PlayerType::Anchors,
        octave: STRINGS_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HALVES),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [3, 4, 5, 6],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: OBOE,
        musician: ANSWERING_PLAYER,
        player_type: PlayerType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [
            None,
            Some(&ANSWER_AT_THE_END),
            Some(&LITTLE_RUN_UP),
            Some(&ANSWER_FALLING),
        ],
        enters: [1, 3, 4, 6],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Voices,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICES,
        musician: BACKUP_SINGERS,
        player_type: PlayerType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [
            None,
            Some(&TRIAD_HELD),
            Some(&TRIAD_QUARTERS),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [3, 4, 5, 6],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: PlayerType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_AND_FIFTH_SPACED),
            Some(&ROOT_AND_FIFTH),
            Some(&WALKING_DOWN),
        ],
        enters: [1, 3, 4, 6],
        accompaniment: Accompaniment::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 1] = [share(SongKind::VerseWithRefrain, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::HookAnswerHookClose, 100.0)];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static BAROQUE_PRESETS: Subgenre = Subgenre {
    genre: POP,
    name: BAROQUE,
    tempo: TempoBand {
        slowest: 92,
        fastest: 108,
    },
    keys: Shares::new(&PIANO_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::Expectation,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::RhythmEcho,
    pre_chorus_tune: Some(&SIXTIES_POP),
    contrast: ContrastStrengths {
        height: Strength::Slight,
        busyness: Strength::None,
        long_notes: Strength::Slight,
        band: Strength::None,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: Grid::Eighths,
    key_change: KeyChange::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Pop,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 3,
        verse: 3,
        pre_chorus: 4,
        chorus: 5,
        bridge: 5,
        solo: 5,
        ending: 5,
        peak: 6,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
