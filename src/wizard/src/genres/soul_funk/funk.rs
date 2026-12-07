// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Funk, as rough presets read from the retired soul and funk template's row: a muted guitar scratching, a clavinet
//! riffing in short bursts, horns stabbing, a saxophone taking the solo, a bass on the one then syncopated, the kick
//! off the beat with ghost notes on the snare, at 100 to 116 beats a minute, mostly on one chord, the Energy kept
//! level. The research note (genres/SOUL_FUNK.md, "Funk, More") gives every player a short part that leaves most of
//! the bar empty, all hitting the first beat hard, one chord with one move for the bridge. The template's sixteenths
//! are folded onto eighths and its swing is not written yet; its sixteen-bar verse sings the hook in its second and
//! fourth lines, and until the wizard writes refrain forms each such verse is written as a verse and a chorus twice,
//! four bars each. Every state and share is judgment.

use llamatron_music_theory::numeral::{KeyScale, I, IV, V};
use llamatron_names::generator_names::{
    ANSWERING_PLAYER, BACKING_PIANO, BASSIST, HORN_SECTION, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{FUNK, FUNK_GENRE};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_KEYS_TRACK,
    MSG_WIZARD_LEAD_TRACK,
};

use crate::band::{hit, Accompaniment, GuitarStyle, Job, PlayerStyle, PlayerType, Tone, Way};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::soul_funk::{
    PRE_CHORUS, THREE_CHORD, THREE_CHORD_BRIDGE, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::genres::strokes::{MUTED_UPBEATS, ONE_STRUM, SCRATCH, SCRATCH_SPARSE};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, EIGHTH, FOUR, FOUR_AND, HORN_ANSWER_LATE, HORN_PUSH_TO_THREE,
    HORN_STAB_ON_ONE, MELODIC_BUSY_HIGH, ONE, ONE_AND, ROOT_HELD, ROOT_WITH_THE_KICK, THREE,
    THREE_AND, TRIAD_HELD, TRIAD_OFFBEATS, TWO_AND,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::FUNK_AND_SOUL;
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
const CLAVINET: i64 = 8;
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 4;
const CLAVINET_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;
/// The bars of each half of a groove: a verse's line and its chorus's hook.
const GROOVE_BARS: usize = 4;

/// The clavinet's riff: the root, the octave at once, then a burst late in the bar, the template's "clavinet riff"
/// folded onto eighths, its flat third and seventh left out.
static CLAV_RIFF: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, Tone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, Tone::Octave, Touch::Plain),
        hit(THREE_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, Tone::Third, Touch::Soft),
        hit(FOUR_AND, EIGHTH, Tone::Fifth, Touch::Plain),
    ],
};

/// The clavinet's riff answered by a chord on the last and.
static CLAV_RIFF_ANSWERED: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, Tone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, Tone::Octave, Touch::Plain),
        hit(TWO_AND, EIGHTH, Tone::Root, Touch::Soft),
        hit(THREE_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(FOUR_AND, EIGHTH, Tone::Triad, Touch::Accent),
    ],
};

/// The root hit hard on the one, then a root off the beat, the octave on three and the fifth late: the template's
/// "on the one then syncopated" folded onto eighths, its flat seventh left out.
static ONE_THEN_SYNCOPATED: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, Tone::Root, Touch::Accent),
        hit(TWO_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(THREE, EIGHTH, Tone::Octave, Touch::Plain),
        hit(FOUR_AND, EIGHTH, Tone::Fifth, Touch::Soft),
    ],
};

/// The retired template's "one chord", "two chord vamp" and "three chord"; the one chord moves to the four and the
/// five for its bridge.
static VERSE: [Share<ChordLoop>; 3] = [
    share(&[I, I, I, I], 55.0),
    share(TWO_CHORD_VAMP, 30.0),
    share(THREE_CHORD, 15.0),
];

static BRIDGE: [Share<ChordLoop>; 3] = [
    share(&[IV, IV, IV, IV, V, V, V, V], 55.0),
    share(TWO_CHORD_BRIDGE, 30.0),
    share(THREE_CHORD_BRIDGE, 15.0),
];

/// The groove never leaves home to set a chorus up.
static HARMONY: [Share<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: Shares::new(&VERSE),
        pre_chorus: Shares::new(&PRE_CHORUS),
        chorus: Shares::new(&VERSE),
        bridge: Shares::new(&BRIDGE),
        approach: I,
    },
    100.0,
)];

/// The retired template's "grooves with a bridge and a solo", each sixteen-bar verse written as a verse and a
/// chorus twice.
static GROOVES_WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 24] = [
    section(Part::Intro, 4),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Bridge, 8),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Solo, 8),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Ending, 2),
];

static GROOVES_WITH_A_BRIDGE: [FormSection; 19] = [
    section(Part::Intro, 4),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Bridge, 8),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Verse, GROOVE_BARS),
    section(Part::Chorus, GROOVE_BARS),
    section(Part::Ending, 2),
];

static WITH_A_CHORUS: [FormSection; 9] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    share(&GROOVES_WITH_A_BRIDGE_AND_A_SOLO, 45.0),
    share(&GROOVES_WITH_A_BRIDGE, 35.0),
    share(&WITH_A_CHORUS, 20.0),
];

static ARCS: [Share<Arc>; 2] = [share(Arc::Level, 55.0), share(Arc::PlayerEachSection, 45.0)];

/// The drummer: the kick on one and three under the hats in quarters, in eighths; then, on sixteenths (WIZ-26.18,
/// after the drumming research), the kick on one and on the "a" of one and of two, the snare on two and four and the
/// hats in sixteenths, accented on the beat; then ghost notes on the snare's "e" and "a" around the backbeat; then the
/// hat opening on the "a" just before each backbeat and the kick adding the "and" of three.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, N, N, N, P, N, N, N, N, N, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, N, N, L, N, N, N, N, N, N, N, L, N, N, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S, L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, N, N, N, P, N, N, N, N, N, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, G, N, N, L, N, N, G, N, G, N, N, L, N, N, G],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S, L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, N, N, N, P, N, N, P, P, N, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, G, N, N, L, N, N, G, N, G, N, N, L, N, N, G],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, S, P, N, L, S, P, S, L, S, P, N, L, S, P, S],
            others: &[(
                Drum::OpenHat,
                &[N, N, N, P, N, N, N, N, N, N, N, P, N, N, N, N],
            )],
        },
    ],
    enters: [1, 3, 6, 8],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::OneBeatOfSnare,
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
        enters: [1, 4, 7, 10],
        accompaniment: Accompaniment::Guitar(&GUITAR_STROKES),
    },
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_KEYS_TRACK,
        sound: CLAVINET,
        musician: BACKING_PIANO,
        player_type: PlayerType::LeavesMostOut,
        octave: CLAVINET_OCTAVE,
        ways: [
            Some(&HORN_STAB_ON_ONE),
            Some(&TRIAD_OFFBEATS),
            Some(&CLAV_RIFF),
            Some(&CLAV_RIFF_ANSWERED),
        ],
        enters: [1, 5, 7, 9],
        accompaniment: Accompaniment::AsWritten,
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
            Some(&HORN_STAB_ON_ONE),
            Some(&HORN_ANSWER_LATE),
            Some(&HORN_PUSH_TO_THREE),
        ],
        enters: [6, 6, 7, 9],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        musician: ANSWERING_PLAYER,
        player_type: PlayerType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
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
            Some(&ROOT_WITH_THE_KICK),
            Some(&ONE_THEN_SYNCOPATED),
            Some(&MELODIC_BUSY_HIGH),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: Accompaniment::AsWritten,
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 1] = [share(SongKind::GrooveAndChant, 100.0)];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::Chant, 100.0)];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 2] = [
    share(LinePlan::LineRefrainLineRefrain, 60.0),
    share(LinePlan::VerseWithRefrain, 40.0),
];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseOneLineTurning, 100.0)];

pub static FUNK_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: FUNK,
    tempo: TempoBand {
        slowest: 100,
        fastest: 116,
    },
    keys: Shares::new(&GUITAR_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::SameFigureThinner,
    pre_chorus_tune: Some(&FUNK_AND_SOUL),
    contrast: ContrastStrengths {
        height: Strength::None,
        busyness: Strength::Slight,
        long_notes: Strength::None,
        band: Strength::Slight,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: Grid::Sixteenths,
    key_change: KeyChange::Never,
    swing: Swing::Sixteenths(54),
    solo: SoloStyle::Soul,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: Some(RiffStyle {
        job: Job::Bass,
        kind: RiffKind::BassGroove,
    }),
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 6,
        verse: 7,
        pre_chorus: 7,
        chorus: 7,
        bridge: 8,
        solo: 6,
        ending: 7,
        peak: 8,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
