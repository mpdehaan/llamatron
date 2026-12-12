// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators: their kinds, their shared settings, and each kind's own settings and the values they take.

use llamatron_core::editing::word::ClosedSet;

use crate::objects::generators::constants::generators;

/// A kind of generator, a closed set: each knows the word a set's file writes it as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeneratorKind {
    Accompaniment,
    Arp,
    Chords,
    Drift,
    Hocket,
    Musician,
    Phrasing,
    Shapes,
    Timing,
}

impl GeneratorKind {
    /// Every kind, in the order of their words.
    pub const ALL: [GeneratorKind; 9] = [
        GeneratorKind::Accompaniment,
        GeneratorKind::Arp,
        GeneratorKind::Chords,
        GeneratorKind::Drift,
        GeneratorKind::Hocket,
        GeneratorKind::Musician,
        GeneratorKind::Phrasing,
        GeneratorKind::Shapes,
        GeneratorKind::Timing,
    ];

    /// The word a set's file writes the kind as.
    pub fn word(self) -> &'static str {
        match self {
            GeneratorKind::Accompaniment => generators::ACCOMPANIMENT,
            GeneratorKind::Arp => generators::ARP,
            GeneratorKind::Chords => generators::CHORDS,
            GeneratorKind::Drift => generators::DRIFT,
            GeneratorKind::Hocket => generators::HOCKET,
            GeneratorKind::Musician => generators::MUSICIAN,
            GeneratorKind::Phrasing => generators::PHRASING,
            GeneratorKind::Shapes => generators::SHAPES,
            GeneratorKind::Timing => generators::TIMING,
        }
    }

    /// The kind a word of a set's file names, or None for a word that names no kind.
    pub fn named(word: &str) -> Option<GeneratorKind> {
        GeneratorKind::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

pub struct DriftDirection;

impl DriftDirection {
    pub const FORWARD: &'static str = "forward";
    pub const LOOP: &'static str = "loop";
    pub(crate) const PENDULUM: &'static str = "pendulum";
    pub(crate) const BROWNIAN: &'static str = "brownian";
}

pub struct NamedProgressionWords;

impl NamedProgressionWords {
    pub const POP: &'static str = "pop";
    pub const ROCK: &'static str = "rock";
    pub const PUNK: &'static str = "punk";
    pub const MINOR: &'static str = "minor";
}

pub(crate) struct StrumDirectionWords;

impl StrumDirectionWords {
    pub(crate) const BY_THE_BEAT: &'static str = "by_the_beat";
    pub(crate) const DOWN: &'static str = "down";
    pub(crate) const UP: &'static str = "up";
    pub(crate) const DOWN_UP: &'static str = "down_up";
}

pub(crate) struct TuningWords;

impl TuningWords {
    pub(crate) const STANDARD: &'static str = "standard";
    pub(crate) const DROP_D: &'static str = "drop_d";
    pub(crate) const OPEN_G: &'static str = "open_g";
    pub(crate) const OPEN_D: &'static str = "open_d";
    pub(crate) const DADGAD: &'static str = "dadgad";
}

pub(crate) struct SingleNotesWords;

impl SingleNotesWords {
    pub(crate) const LEAVE: &'static str = "leave";
    pub(crate) const POWER_CHORD: &'static str = "power_chord";
    pub(crate) const SCALE_CHORD: &'static str = "scale_chord";
    pub(crate) const OCTAVE: &'static str = "octave";
    pub(crate) const THIRD_ABOVE: &'static str = "third_above";
    pub(crate) const DOUBLE_STOP: &'static str = "double_stop";
}

pub(crate) struct ChordColorWords;

impl ChordColorWords {
    pub(crate) const AS_WRITTEN: &'static str = "as_written";
    pub(crate) const ADD_9: &'static str = "add_9";
    pub(crate) const SUS_2: &'static str = "sus_2";
    pub(crate) const SUS_4: &'static str = "sus_4";
    pub(crate) const NO_THIRD: &'static str = "no_third";
}

pub(crate) struct ApproachWords;

impl ApproachWords {
    pub(crate) const OFF: &'static str = "off";
    pub(crate) const FROM_BELOW: &'static str = "from_below";
    pub(crate) const FROM_ABOVE: &'static str = "from_above";
}

pub struct StrokeWords;

impl StrokeWords {
    pub const NOTHING: &'static str = "nothing";
    pub const DOWN: &'static str = "down";
    pub const UP: &'static str = "up";
    pub const MUTE: &'static str = "mute";
    pub const STAB: &'static str = "stab";
    pub const BASS: &'static str = "bass";
    pub const MUTED_BASS: &'static str = "muted_bass";
    pub const SQUEAL: &'static str = "squeal";
    pub const ALT_BASS: &'static str = "alt_bass";
    pub const STRING_1: &'static str = "string_1";
    pub const STRING_2: &'static str = "string_2";
    pub const STRING_3: &'static str = "string_3";
    pub const STRING_4: &'static str = "string_4";
}

pub static STROKES: &[&str] = &[
    "nothing",
    "down",
    "up",
    "mute",
    "stab",
    "bass",
    "muted_bass",
    "alt_bass",
    "squeal",
    "string_1",
    "string_2",
    "string_3",
    "string_4",
];

pub struct ReadyBarWords;

impl ReadyBarWords {
    pub const FOLK_STRUM: &'static str = "folk_strum";
    pub const BOOM_CHICK: &'static str = "boom_chick";
    pub const BACKBEAT: &'static str = "backbeat";
    pub const SHUFFLE: &'static str = "shuffle";
    pub const SCRATCH: &'static str = "scratch";
    pub const HELD: &'static str = "held";
    pub const DISCO: &'static str = "disco";
}

/// When a generator starts its run over, a closed set: each knows the word a set's file writes it as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeneratorRestart {
    EveryClip,
    OnNewScene,
    WholeSong,
}

impl GeneratorRestart {
    /// Every Restart, in the order a page offers them.
    pub(crate) const ALL: [GeneratorRestart; 3] =
        [GeneratorRestart::EveryClip, GeneratorRestart::OnNewScene, GeneratorRestart::WholeSong];

    /// The word a set's file writes the Restart as.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            GeneratorRestart::EveryClip => "every_clip",
            GeneratorRestart::OnNewScene => "on_new_scene",
            GeneratorRestart::WholeSong => "whole_song",
        }
    }
}

pub const GENERATOR_RESTART: &str = "restart";

pub const GENERATOR_ENABLED: &str = "enabled";

pub struct AccompanimentWords;

impl AccompanimentWords {
    pub const MODE: &'static str = "mode";
    pub const STYLE: &'static str = "style";
    pub const DIRECTION: &'static str = "direction";
    pub(crate) const SHAPE: &'static str = "shape";
    pub(crate) const TUNING: &'static str = "tuning";
    pub(crate) const POSITION: &'static str = "position";
    pub(crate) const CAPO: &'static str = "capo";
    pub(crate) const STRINGS: &'static str = "strings";
    pub const SINGLE_NOTES: &'static str = "single_notes";
    pub(crate) const COLOR: &'static str = "color";
    pub const STROKES: &'static str = "strokes";
    pub(crate) const BAR: &'static str = "bar";
    pub(crate) const ACCENTS: &'static str = "accents";
    pub(crate) const CELL: &'static str = "cell";
    pub(crate) const LET_RING: &'static str = "let_ring";
    pub(crate) const SPREAD: &'static str = "spread";
    pub(crate) const FADE: &'static str = "fade";
    pub(crate) const LOOSE_TIMING: &'static str = "loose_timing";
    pub(crate) const UPSTROKE: &'static str = "upstroke";
    pub(crate) const APPROACH: &'static str = "approach";
}

/// How an Accompaniment in keys/band mode plays each chord, a closed set of figures players build from a chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccompanimentStyle {
    AlbertiBass,
    ArpeggioDown,
    ArpeggioUp,
    ArpeggioUpAndDown,
    QuarterNoteChords,
    ShortBeatChords,
    BoomChick,
    HammeredEighths,
    OctaveBass,
    OomPah,
    Ostinato,
    PumpingEighths,
    RockingBrokenChord,
    ShellVoicing,
    Stride,
    TwoFeel,
    WalkingBass,
}

impl ClosedSet for AccompanimentStyle {
    const ALL: &'static [AccompanimentStyle] = &[
        AccompanimentStyle::AlbertiBass,
        AccompanimentStyle::ArpeggioDown,
        AccompanimentStyle::ArpeggioUp,
        AccompanimentStyle::ArpeggioUpAndDown,
        AccompanimentStyle::QuarterNoteChords,
        AccompanimentStyle::ShortBeatChords,
        AccompanimentStyle::BoomChick,
        AccompanimentStyle::HammeredEighths,
        AccompanimentStyle::OctaveBass,
        AccompanimentStyle::OomPah,
        AccompanimentStyle::Ostinato,
        AccompanimentStyle::PumpingEighths,
        AccompanimentStyle::RockingBrokenChord,
        AccompanimentStyle::ShellVoicing,
        AccompanimentStyle::Stride,
        AccompanimentStyle::TwoFeel,
        AccompanimentStyle::WalkingBass,
    ];

    const WORDS: &'static [&'static str] = &[
        AccompanimentStyleWords::ALBERTI_BASS,
        AccompanimentStyleWords::ARPEGGIO_DOWN,
        AccompanimentStyleWords::ARPEGGIO_UP,
        AccompanimentStyleWords::ARPEGGIO_UP_AND_DOWN,
        AccompanimentStyleWords::QUARTER_NOTE_CHORDS,
        AccompanimentStyleWords::SHORT_BEAT_CHORDS,
        AccompanimentStyleWords::BOOM_CHICK,
        AccompanimentStyleWords::HAMMERED_EIGHTHS,
        AccompanimentStyleWords::OCTAVE_BASS,
        AccompanimentStyleWords::OOM_PAH,
        AccompanimentStyleWords::OSTINATO,
        AccompanimentStyleWords::PUMPING_EIGHTHS,
        AccompanimentStyleWords::ROCKING_BROKEN_CHORD,
        AccompanimentStyleWords::SHELL_VOICING,
        AccompanimentStyleWords::STRIDE,
        AccompanimentStyleWords::TWO_FEEL,
        AccompanimentStyleWords::WALKING_BASS,
    ];
}

pub(crate) struct AccompanimentStyleWords;

impl AccompanimentStyleWords {
    pub(crate) const ALBERTI_BASS: &'static str = "alberti_bass";
    pub(crate) const ARPEGGIO_DOWN: &'static str = "arpeggio_down";
    pub(crate) const ARPEGGIO_UP: &'static str = "arpeggio_up";
    pub(crate) const ARPEGGIO_UP_AND_DOWN: &'static str = "arpeggio_up_and_down";
    pub(crate) const QUARTER_NOTE_CHORDS: &'static str = "quarter_note_chords";
    pub(crate) const SHORT_BEAT_CHORDS: &'static str = "short_beat_chords";
    pub(crate) const BOOM_CHICK: &'static str = "boom_chick";
    pub(crate) const HAMMERED_EIGHTHS: &'static str = "hammered_eighths";
    pub(crate) const OCTAVE_BASS: &'static str = "octave_bass";
    pub(crate) const OOM_PAH: &'static str = "oom_pah";
    pub(crate) const OSTINATO: &'static str = "ostinato";
    pub(crate) const PUMPING_EIGHTHS: &'static str = "pumping_eighths";
    pub(crate) const ROCKING_BROKEN_CHORD: &'static str = "rocking_broken_chord";
    pub(crate) const SHELL_VOICING: &'static str = "shell_voicing";
    pub(crate) const STRIDE: &'static str = "stride";
    pub(crate) const TWO_FEEL: &'static str = "two_feel";
    pub(crate) const WALKING_BASS: &'static str = "walking_bass";
}

pub struct ChordQualityWords;

impl ChordQualityWords {
    pub const MAJOR: &'static str = "major";
    pub const MINOR: &'static str = "minor";
    pub const DIMINISHED: &'static str = "diminished";
    pub const AUGMENTED: &'static str = "augmented";
}

pub struct ShapeWords;

impl ShapeWords {
    pub const DENSITY: &'static str = "density";
    pub const SWELL: &'static str = "swell";
    pub const ARTICULATE: &'static str = "articulate";
}

pub static SHAPES: &[&str] = &["density", "swell", "articulate"];

pub static PLACED_SHAPES: &[&str] = &["density", "articulate"];

pub struct ShapeThenWords;

impl ShapeThenWords {
    pub const HOLD: &'static str = "hold";
    pub const REPEAT: &'static str = "repeat";
    pub const BOUNCE: &'static str = "bounce";
}

pub struct DriftValue;

impl DriftValue {
    pub(crate) const DEGREE_RANDOM: &'static str = "degree_random";
    pub(crate) const SCALE_PROBABILITY: &'static str = "scale_probability";
    pub(crate) const ROOT_PROBABILITY: &'static str = "root_probability";
}
