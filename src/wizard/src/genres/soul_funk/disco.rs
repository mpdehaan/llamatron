// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Disco, as rough presets read from the retired soul and funk template's row: a muted guitar scratching, an electric
//! piano on held chords, horns swelling, backing voices on held vowels, an octave bass, the kick on every beat with
//! the hats opening on the offbeats, no solo, a bridge that breaks down, sixteen-bar sections, at 112 to 128 beats a
//! minute, in minor keys three songs in four. The research note (genres/SOUL_FUNK.md, "Disco, More") gives the kick
//! on every beat, the open hat on every offbeat, octave bass, a thin guitar of muted scratches, almost no solos and a
//! break in a solo's place; the congas are not in the kit yet and the template's sixteenths are folded onto eighths.
//! Every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, I, III, IV, V, VI, VII};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{
    BACKING_PIANO, BACKUP_SINGERS, BASSIST, HORN_SECTION, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{DISCO, FUNK_GENRE};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_KEYS_TRACK,
    MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{
    hit, Accompaniment, GuitarStyle, Job, KeysBandStyle, PlayerStyle, PlayerType, Tone, Way,
};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::PIANO_KEYS;
use crate::genres::soul_funk::{PRE_CHORUS, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP};
use crate::genres::strokes::{MUTED_UPBEATS, ONE_STRUM, SCRATCH, SCRATCH_SPARSE};
use crate::genres::ways::{
    DOTTED_QUARTER, EIGHTH, FOUR, FOUR_AND, HALF, HIGH_TRIAD_HELD, ONE, ONE_AND, QUARTER,
    ROOT_HELD, ROOT_QUARTERS, THREE, THREE_AND, TRIAD_HALVES, TRIAD_HELD, TWO, TWO_AND,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::LOOP_POP;
use crate::riff::{RiffKind, RiffStyle};
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{Touch, G, L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const MUTED_GUITAR: i64 = 29;
const ELECTRIC_PIANO: i64 = 5;
const HORNS: i64 = 62;
const VOICES: i64 = 53;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 4;
const PIANO_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;
/// The bars of an extended intro, verse, chorus and bridge.
const LONG_BARS: usize = 16;

/// The root low on each beat and the octave high on each offbeat: the retired template's "octaves on the offbeats".
static OCTAVES_ON_THE_OFFBEATS: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, Tone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, Tone::Octave, Touch::Plain),
        hit(TWO, EIGHTH, Tone::Root, Touch::Plain),
        hit(TWO_AND, EIGHTH, Tone::Octave, Touch::Plain),
        hit(THREE, EIGHTH, Tone::Root, Touch::Accent),
        hit(THREE_AND, EIGHTH, Tone::Octave, Touch::Plain),
        hit(FOUR, EIGHTH, Tone::Root, Touch::Plain),
        hit(FOUR_AND, EIGHTH, Tone::Octave, Touch::Plain),
    ],
};

/// A chord held for a beat and a half, another pushed into three, a rest, and one on four: the retired template's
/// "electric piano chords" folded onto eighths.
static PIANO_PUSHES: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, Tone::Triad, Touch::Accent),
        hit(TWO_AND, QUARTER, Tone::Triad, Touch::Plain),
        hit(FOUR, QUARTER, Tone::Triad, Touch::Plain),
    ],
};

/// The chord held for two beats and struck again with a push before four.
static PIANO_HALF_AND_PUSH: Way = Way {
    hits: &[
        hit(ONE, HALF, Tone::Triad, Touch::Accent),
        hit(THREE_AND, DOTTED_QUARTER, Tone::Triad, Touch::Plain),
    ],
};

/// The retired template's "minor four chord" and "minor with a fall".
static MINOR_VERSE: [Share<ChordLoop>; 2] = [
    share(&[I, IV, VII, III], 60.0),
    share(&[I, VII, VI, V], 40.0),
];

static MINOR_CHORUS: [Share<ChordLoop>; 2] =
    [share(&[I, VII, VI, V], 60.0), share(&[VI, VII, I, I], 40.0)];

static MINOR_BRIDGE: [Share<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static MINOR_PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[VI, VI, VII, VII], 100.0)];

/// The retired template's "one chord" and "two chord vamp".
static MAJOR_VERSE: [Share<ChordLoop>; 2] =
    [share(&[I, I, I, I], 60.0), share(TWO_CHORD_VAMP, 40.0)];

static MAJOR_BRIDGE: [Share<ChordLoop>; 2] = [
    share(&[IV, IV, IV, IV, V, V, V, V], 60.0),
    share(TWO_CHORD_BRIDGE, 40.0),
];

static HARMONY: [Share<ScaleHarmony>; 2] = [
    share(
        ScaleHarmony {
            scale: KeyScale::Minor,
            verse: Shares::new(&MINOR_VERSE),
            pre_chorus: Shares::new(&MINOR_PRE_CHORUS),
            chorus: Shares::new(&MINOR_CHORUS),
            bridge: Shares::new(&MINOR_BRIDGE),
            approach: VII,
        },
        75.0,
    ),
    share(
        ScaleHarmony {
            scale: KeyScale::Major,
            verse: Shares::new(&MAJOR_VERSE),
            pre_chorus: Shares::new(&PRE_CHORUS),
            chorus: Shares::new(&MAJOR_VERSE),
            bridge: Shares::new(&MAJOR_BRIDGE),
            approach: V,
        },
        25.0,
    ),
];

/// The retired template's forms, with its sixteen-bar sections; the long form's doubled intro is one intro of
/// sixteen bars, and its outro is left to the ending.
static WITH_A_BREAK: [FormSection; 9] = [
    section(Part::Intro, 8),
    section(Part::Verse, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Verse, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Bridge, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Ending, 2),
];

static LONG: [FormSection; 10] = [
    section(Part::Intro, LONG_BARS),
    section(Part::Verse, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Verse, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Bridge, LONG_BARS),
    section(Part::Bridge, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Chorus, LONG_BARS),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 2] = [share(&WITH_A_BREAK, 60.0), share(&LONG, 40.0)];

static ARCS: [Share<Arc>; 2] = [
    share(Arc::RisingInSteps, 60.0),
    share(Arc::OneLongBreakdown, 40.0),
];

/// The drummer: the hats closed on the beat and open on every offbeat in every state, the style's mark; the kick on
/// every beat at one loudness (the drumming styles' disco); the clap, then the snare, on two and four; and a tambourine over it at the fullest.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[P, N, P, N, P, N, P, N],
            backbeat: Drum::Clap,
            backbeat_beats: &[N, N, S, N, N, N, S, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[(Drum::OpenHat, &[N, S, N, S, N, S, N, S])],
        },
        DrumBar {
            kick: &[P, N, P, N, P, N, P, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[(Drum::OpenHat, &[N, S, N, L, N, S, N, L])],
        },
        DrumBar {
            kick: &[P, N, P, N, P, N, P, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[(Drum::OpenHat, &[N, L, N, P, N, L, N, P])],
        },
        DrumBar {
            kick: &[P, N, N, N, P, N, N, N, P, N, N, N, P, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, G, N, G, L, G, N, G, N, G, N, G, L, G, N, G],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, N, N, N, N, N, N, P, N, N, N, N, N, N, N],
            others: &[
                (
                    Drum::OpenHat,
                    &[N, N, L, N, N, N, P, N, N, N, L, N, N, N, P, N],
                ),
                (Drum::Tambourine, &[S, S, L, S, S, S, L, S]),
            ],
        },
    ],
    enters: [1, 4, 6, 9],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::KickKeepsGoing,
};

/// The muted guitarist: one chord rung, then scratches on the ands, then muting on the beat and sounding up on the
/// and, then the template's scratching. The retired soul rhythm player's third level: tight.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [
        Some(ONE_STRUM),
        Some(SCRATCH_SPARSE),
        Some(MUTED_UPBEATS),
        Some(SCRATCH),
    ],
    spread: 6,
    loose_timing: 0,
};

/// The piano: the chord held and the pushes as written, then short beat chords on every beat at the fullest.
static PIANO_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, None, None, Some(AccompanimentStyle::ShortBeatChords)],
};

/// The bass: the root as written, then the octave bass, the low root on the beat and the high root short between
/// (catalog 34), then the octaves on the offbeats as written.
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, None, Some(AccompanimentStyle::OctaveBass), None],
};

static PLAYERS: [PlayerStyle; 5] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: MUTED_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: PlayerType::Busy,
        octave: GUITAR_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
        ],
        enters: [3, 4, 7, 10],
        accompaniment: Accompaniment::Guitar(&GUITAR_STROKES),
    },
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_KEYS_TRACK,
        sound: ELECTRIC_PIANO,
        musician: BACKING_PIANO,
        player_type: PlayerType::Anchors,
        octave: PIANO_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&PIANO_HALF_AND_PUSH),
            Some(&PIANO_PUSHES),
            Some(&TRIAD_HELD),
        ],
        enters: [1, 5, 7, 9],
        accompaniment: Accompaniment::KeysBand(&PIANO_FIGURES),
    },
    PlayerStyle {
        job: Job::Color,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        musician: HORN_SECTION,
        player_type: PlayerType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        ways: [
            None,
            Some(&TRIAD_HELD),
            Some(&TRIAD_HALVES),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [6, 6, 7, 9],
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
            Some(&TRIAD_HALVES),
            Some(&HIGH_TRIAD_HELD),
        ],
        enters: [6, 6, 7, 9],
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
            Some(&ROOT_QUARTERS),
            Some(&ROOT_HELD),
            Some(&OCTAVES_ON_THE_OFFBEATS),
        ],
        enters: [2, 4, 6, 8],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::ContrastingVerseAndChorus, 60.0),
    share(SongKind::VerseAndChorusOnOneLoop, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 3] = [
    share(LinePlan::HookEveryLine, 50.0),
    share(LinePlan::QuestionAndAnswerTwice, 30.0),
    share(LinePlan::Chant, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseLineAndAnswer, 100.0)];

pub static DISCO_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: DISCO,
    tempo: TempoBand {
        slowest: 112,
        fastest: 128,
    },
    keys: Shares::new(&PIANO_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::Expectation,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::OppositeShape,
    pre_chorus_tune: Some(&LOOP_POP),
    contrast: ContrastStrengths {
        height: Strength::Clear,
        busyness: Strength::Clear,
        long_notes: Strength::Strong,
        band: Strength::Strong,
    },
    pre_chorus_share: PreChorusShare::Often,
    grid: Grid::Sixteenths,
    key_change: KeyChange::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Soul,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: Some(RiffStyle {
        job: Job::Bass,
        kind: RiffKind::OctaveBass,
    }),
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 4,
        verse: 6,
        pre_chorus: 7,
        chorus: 8,
        bridge: 3,
        solo: 7,
        ending: 7,
        peak: 9,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
