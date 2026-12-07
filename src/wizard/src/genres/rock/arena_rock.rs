// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arena rock: a big chorus built to be sung back, over distorted power chords that are palm-muted in the verse and
//! ring open in the chorus, an organ filling the middle once the song lifts, a bass locked to the kick and then
//! pumping eighths, a melodic guitar solo, backing voices only at the peak, and a pre-chorus that climbs into each
//! chorus, at 110 to 145 beats a minute, in a major key three songs in four. Every list is a recipe from the subgenre
//! research note (genres/ROCK.md, "Arena Rock"), its shares and its tempo band judgment until measured.

use llamatron_model::values::tables::note::NoteName;
use llamatron_music_theory::numeral::{KeyScale, FLAT_VI, FLAT_VII, I, II, III, IV, V, VI, VII};
use llamatron_names::file_format::{AccompanimentStyle, Stroke};
use llamatron_names::generator_names::{
    BACKING_ORGAN, BACKUP_SINGERS, BASSIST, LEAD_GUITARIST, RHYTHM_GUITARIST,
};
use llamatron_names::genre_names::{ARENA_ROCK, ROCK};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
    MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{Accompaniment, GuitarStyle, Job, KeysBandStyle, PlayerStyle, PlayerType};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, HIGH_TRIAD_HELD, POWER_RINGING, ROOT_EIGHTHS_TO_OCTAVE,
    ROOT_HELD, ROOT_WITH_THE_KICK, TRIAD_HELD,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::ROCK_ANTHEM;
use crate::shares::{share, Share, Shares};
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the band, counted from 1.
const DISTORTION_GUITAR: i64 = 31;
const OVERDRIVEN_GUITAR: i64 = 30;
/// The tune an octave above the rhythm guitars, which play in its register, in scale steps.
const TUNE_OCTAVE_UP: i64 = 7;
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

static KEYS: [Share<&str>; 5] = [
    Share {
        value: NoteName::E,
        weight: 30.0,
    },
    Share {
        value: NoteName::A,
        weight: 25.0,
    },
    Share {
        value: NoteName::D,
        weight: 20.0,
    },
    Share {
        value: NoteName::G,
        weight: 15.0,
    },
    Share {
        value: NoteName::C,
        weight: 10.0,
    },
];

static MAJOR_VERSE: [Share<ChordLoop>; 4] = [
    Share {
        value: &[I, FLAT_VII, IV, I],
        weight: 30.0,
    },
    Share {
        value: &[I, V, VI, IV],
        weight: 20.0,
    },
    Share {
        value: &[VI, IV, I, V],
        weight: 25.0,
    },
    Share {
        value: &[I, IV, VI, V],
        weight: 25.0,
    },
];

static MAJOR_PRE_CHORUS: [Share<ChordLoop>; 4] = [
    Share {
        value: &[IV, V, IV, V],
        weight: 35.0,
    },
    Share {
        value: &[II, II, V, V],
        weight: 20.0,
    },
    Share {
        value: &[VI, IV, V, V],
        weight: 25.0,
    },
    Share {
        value: &[IV, IV, V, V],
        weight: 20.0,
    },
];

static MAJOR_CHORUS: [Share<ChordLoop>; 4] = [
    Share {
        value: &[I, V, VI, IV],
        weight: 30.0,
    },
    Share {
        value: &[I, FLAT_VII, IV, I],
        weight: 25.0,
    },
    Share {
        value: &[IV, I, V, VI],
        weight: 20.0,
    },
    Share {
        value: &[I, IV, VI, V],
        weight: 25.0,
    },
];

static MAJOR_BRIDGE: [Share<ChordLoop>; 3] = [
    Share {
        value: &[VI, IV, I, V],
        weight: 35.0,
    },
    Share {
        value: &[FLAT_VI, FLAT_VII, I, I],
        weight: 30.0,
    },
    Share {
        value: &[VI, V, IV, V],
        weight: 35.0,
    },
];

/// In a minor key every numeral is the minor scale's own chord: VI and VII are the major chords a step and a
/// half and a whole step under the home chord.
static MINOR_VERSE: [Share<ChordLoop>; 4] = [
    Share {
        value: &[I, VI, VII, I],
        weight: 35.0,
    },
    Share {
        value: &[I, VII, VI, VII],
        weight: 25.0,
    },
    Share {
        value: &[VI, VII, I, I],
        weight: 20.0,
    },
    Share {
        value: &[I, IV, VI, VII],
        weight: 20.0,
    },
];

static MINOR_PRE_CHORUS: [Share<ChordLoop>; 3] = [
    Share {
        value: &[VI, VII, VI, VII],
        weight: 40.0,
    },
    Share {
        value: &[IV, IV, VII, VII],
        weight: 30.0,
    },
    Share {
        value: &[IV, VI, VII, VII],
        weight: 30.0,
    },
];

static MINOR_CHORUS: [Share<ChordLoop>; 3] = [
    Share {
        value: &[I, VII, VI, VII],
        weight: 30.0,
    },
    Share {
        value: &[VI, VII, I, I],
        weight: 30.0,
    },
    Share {
        value: &[I, VI, III, VII],
        weight: 40.0,
    },
];

static MINOR_BRIDGE: [Share<ChordLoop>; 2] = [
    Share {
        value: &[IV, VI, VII, VII],
        weight: 50.0,
    },
    Share {
        value: &[VI, III, VII, VII],
        weight: 50.0,
    },
];

static HARMONY: [Share<ScaleHarmony>; 2] = [
    Share {
        value: ScaleHarmony {
            scale: KeyScale::Major,
            verse: Shares::new(&MAJOR_VERSE),
            pre_chorus: Shares::new(&MAJOR_PRE_CHORUS),
            chorus: Shares::new(&MAJOR_CHORUS),
            bridge: Shares::new(&MAJOR_BRIDGE),
            approach: V,
        },
        weight: 75.0,
    },
    Share {
        value: ScaleHarmony {
            scale: KeyScale::Minor,
            verse: Shares::new(&MINOR_VERSE),
            pre_chorus: Shares::new(&MINOR_PRE_CHORUS),
            chorus: Shares::new(&MINOR_CHORUS),
            bridge: Shares::new(&MINOR_BRIDGE),
            approach: VII,
        },
        weight: 25.0,
    },
];

/// The intro states the hook; a pre-chorus climbs into each chorus; the middle is a solo or a bridge; the last
/// chorus is doubled; the ending holds the last chord.
static WITH_A_SOLO: [FormSection; 11] = [
    section(Part::Intro, 8),
    section(Part::Verse, 16),
    section(Part::PreChorus, 4),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::PreChorus, 4),
    section(Part::Chorus, 8),
    section(Part::Solo, 16),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 11] = [
    section(Part::Intro, 4),
    section(Part::Verse, 8),
    section(Part::PreChorus, 4),
    section(Part::Chorus, 8),
    section(Part::Verse, 8),
    section(Part::PreChorus, 4),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static WITHOUT_A_PRE_CHORUS: [FormSection; 9] = [
    section(Part::Intro, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Solo, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 3] = [
    Share {
        value: &WITH_A_SOLO,
        weight: 40.0,
    },
    Share {
        value: &WITH_A_BRIDGE,
        weight: 35.0,
    },
    Share {
        value: &WITHOUT_A_PRE_CHORUS,
        weight: 25.0,
    },
];

static ARCS: [Share<Arc>; 3] = [
    Share {
        value: Arc::RisingInSteps,
        weight: 60.0,
    },
    Share {
        value: Arc::LoudChoruses,
        weight: 25.0,
    },
    Share {
        value: Arc::OneLongClimb,
        weight: 15.0,
    },
];

/// The drummer: the hats closed in quarters, then in eighths, then the ride, then the hats half open on every beat;
/// the snare loud on two and four from the verse on; the kick pushing more as the song lifts.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, S, N, N, N, S, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, N, S, N, P, N, S, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, N, L, P, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, P, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::Ride,
            cymbal_beats: &[L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, L, P, N, P],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
    ],
    enters: [1, 3, 6, 8],
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist's strokes over the held power chord: one chord rung through the bar; palm-muted eighths, the first
/// struck open; downstrokes on every beat, ringing; and the chord pushed ahead of three, ringing.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some([
            Stroke::DOWN,
            Stroke::NOTHING,
            Stroke::NOTHING,
            Stroke::NOTHING,
            Stroke::NOTHING,
            Stroke::NOTHING,
            Stroke::NOTHING,
            Stroke::NOTHING,
        ]),
        Some([
            Stroke::DOWN,
            Stroke::MUTE,
            Stroke::MUTE,
            Stroke::MUTE,
            Stroke::MUTE,
            Stroke::MUTE,
            Stroke::MUTE,
            Stroke::MUTE,
        ]),
        Some([
            Stroke::DOWN,
            Stroke::NOTHING,
            Stroke::DOWN,
            Stroke::NOTHING,
            Stroke::DOWN,
            Stroke::NOTHING,
            Stroke::DOWN,
            Stroke::NOTHING,
        ]),
        Some([
            Stroke::DOWN,
            Stroke::NOTHING,
            Stroke::NOTHING,
            Stroke::DOWN,
            Stroke::NOTHING,
            Stroke::NOTHING,
            Stroke::DOWN,
            Stroke::NOTHING,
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
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, None, Some(AccompanimentStyle::PumpingEighths), None],
};

static PLAYERS: [PlayerStyle; 5] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: DISTORTION_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: PlayerType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
        ],
        enters: [1, 3, 6, 8],
        accompaniment: Accompaniment::Guitar(&GUITAR),
    },
    PlayerStyle {
        job: Job::Color,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ROCK_ORGAN,
        musician: BACKING_ORGAN,
        player_type: PlayerType::Anchors,
        octave: ORGAN_OCTAVE,
        ways: [
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
            Some(&TRIAD_HELD),
        ],
        enters: [5, 6, 7, 9],
        accompaniment: Accompaniment::KeysBand(&ORGAN_FIGURES),
    },
    PlayerStyle {
        job: Job::Lead,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: OVERDRIVEN_GUITAR,
        musician: LEAD_GUITARIST,
        player_type: PlayerType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [7, 7, 8, 9],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Voices,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICE_OOHS,
        musician: BACKUP_SINGERS,
        player_type: PlayerType::Anchors,
        octave: VOICES_OCTAVE,
        ways: [None, None, None, Some(&HIGH_TRIAD_HELD)],
        enters: [9, 9, 9, 9],
        accompaniment: Accompaniment::AsWritten,
    },
    PlayerStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: PICKED_BASS,
        musician: BASSIST,
        player_type: PlayerType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_WITH_THE_KICK),
            Some(&ROOT_HELD),
            Some(&ROOT_EIGHTHS_TO_OCTAVE),
        ],
        enters: [1, 3, 6, 8],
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
    share(LinePlan::ThreeHooksAndATail, 50.0),
    share(LinePlan::HookEveryLine, 30.0),
    share(LinePlan::StatementRestatementDepartureReturn, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 2] = [
    share(LinePlan::VerseLineAndAnswer, 60.0),
    share(LinePlan::VerseOneLineTurning, 40.0),
];

pub static ARENA_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ARENA_ROCK,
    tempo: TempoBand {
        slowest: 110,
        fastest: 145,
    },
    keys: Shares::new(&KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockHookExpectedRest,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::Nothing,
    pre_chorus_tune: Some(&ROCK_ANTHEM),
    contrast: ContrastStrengths {
        height: Strength::Strong,
        busyness: Strength::Clear,
        long_notes: Strength::Strong,
        band: Strength::Clear,
    },
    pre_chorus_share: PreChorusShare::Usual,
    grid: Grid::Sixteenths,
    key_change: KeyChange::HalfTheSongs,
    swing: Swing::Straight,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 5,
        verse: 4,
        pre_chorus: 6,
        chorus: 7,
        bridge: 4,
        solo: 8,
        ending: 7,
        peak: 10,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: OVERDRIVEN_GUITAR,
    tune_transpose: TUNE_OCTAVE_UP,
};
