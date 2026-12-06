// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators: their kinds, their shared settings, and each kind's own settings and the values they take.

use crate::{generator_names, spec};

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
            GeneratorKind::Accompaniment => generator_names::ACCOMPANIMENT,
            GeneratorKind::Arp => generator_names::ARP,
            GeneratorKind::Chords => generator_names::CHORDS,
            GeneratorKind::Drift => spec::DRIFT,
            GeneratorKind::Hocket => generator_names::HOCKET,
            GeneratorKind::Musician => generator_names::MUSICIAN,
            GeneratorKind::Phrasing => generator_names::PHRASING,
            GeneratorKind::Shapes => generator_names::SHAPES,
            GeneratorKind::Timing => generator_names::TIMING,
        }
    }

    /// The kind a word of a set's file names, or None for a word that names no kind.
    pub fn named(word: &str) -> Option<GeneratorKind> {
        GeneratorKind::ALL
            .into_iter()
            .find(|kind| kind.word() == word)
    }
}

pub struct DriftDirection;

impl DriftDirection {
    pub const FORWARD: &'static str = "forward";
    pub const LOOP: &'static str = "loop";
    pub const PENDULUM: &'static str = "pendulum";
    pub const BROWNIAN: &'static str = "brownian";
}

pub static DRIFT_DIRECTIONS: &[&str] = &["forward", "loop", "pendulum", "brownian"];

pub struct NamedProgression;

impl NamedProgression {
    pub const POP: &'static str = "pop";
    pub const FIFTIES: &'static str = "fifties";
    pub const SAD_POP: &'static str = "sad_pop";
    pub const EPIC: &'static str = "epic";
    pub const HOPEFUL: &'static str = "hopeful";
    pub const ROCK: &'static str = "rock";
    pub const MIXOLYDIAN_ROCK: &'static str = "mixolydian_rock";
    pub const POWER_BALLAD: &'static str = "power_ballad";
    pub const GRUNGE: &'static str = "grunge";
    pub const PUNK: &'static str = "punk";
    pub const ROYAL_ROAD: &'static str = "royal_road";
    pub const HIP_HOP_LOOP: &'static str = "hip_hop_loop";
    pub const TWELVE_BAR_BLUES: &'static str = "twelve_bar_blues";
    pub const QUICK_CHANGE_BLUES: &'static str = "quick_change_blues";
    pub const EIGHT_BAR_BLUES: &'static str = "eight_bar_blues";
    pub const JAZZ_TURNAROUND: &'static str = "jazz_turnaround";
    pub const LONG_TURNAROUND: &'static str = "long_turnaround";
    pub const CIRCLE_OF_FIFTHS: &'static str = "circle_of_fifths";
    pub const RHYTHM_CHANGES: &'static str = "rhythm_changes";
    pub const FOLK: &'static str = "folk";
    pub const GOSPEL: &'static str = "gospel";
    pub const PACHELBEL: &'static str = "pachelbel";
    pub const ANDALUSIAN: &'static str = "andalusian";
    pub const MINOR: &'static str = "minor";
}

pub struct StrumDirection;

impl StrumDirection {
    pub const BY_THE_BEAT: &'static str = "by_the_beat";
    pub const DOWN: &'static str = "down";
    pub const UP: &'static str = "up";
    pub const DOWN_UP: &'static str = "down_up";
}

pub struct Tuning;

impl Tuning {
    pub const STANDARD: &'static str = "standard";
    pub const DROP_D: &'static str = "drop_d";
    pub const OPEN_G: &'static str = "open_g";
    pub const OPEN_D: &'static str = "open_d";
    pub const DADGAD: &'static str = "dadgad";
}

pub static TUNINGS: &[&str] = &["standard", "drop_d", "open_g", "open_d", "dadgad"];

pub struct SingleNotes;

impl SingleNotes {
    pub const LEAVE: &'static str = "leave";
    pub const POWER_CHORD: &'static str = "power_chord";
    pub const SCALE_CHORD: &'static str = "scale_chord";
    pub const OCTAVE: &'static str = "octave";
    pub const THIRD_ABOVE: &'static str = "third_above";
    pub const DOUBLE_STOP: &'static str = "double_stop";
}

pub static SINGLE_NOTES: &[&str] = &[
    "leave",
    "power_chord",
    "scale_chord",
    "octave",
    "third_above",
    "double_stop",
];

pub struct ChordColor;

impl ChordColor {
    pub const AS_WRITTEN: &'static str = "as_written";
    pub const ADD_9: &'static str = "add_9";
    pub const SUS_2: &'static str = "sus_2";
    pub const SUS_4: &'static str = "sus_4";
    pub const NO_THIRD: &'static str = "no_third";
}

pub static CHORD_COLORS: &[&str] = &["as_written", "add_9", "sus_2", "sus_4", "no_third"];

pub struct Approach;

impl Approach {
    pub const OFF: &'static str = "off";
    pub const FROM_BELOW: &'static str = "from_below";
    pub const FROM_ABOVE: &'static str = "from_above";
}

pub static APPROACHES: &[&str] = &["off", "from_below", "from_above"];

pub struct Stroke;

impl Stroke {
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

pub struct ReadyBar;

impl ReadyBar {
    pub const FOLK_STRUM: &'static str = "folk_strum";
    pub const BOOM_CHICK: &'static str = "boom_chick";
    pub const TRAVIS_PICK: &'static str = "travis_pick";
    pub const CROSSPICK: &'static str = "crosspick";
    pub const FOUR_TO_THE_BAR: &'static str = "four_to_the_bar";
    pub const BACKBEAT: &'static str = "backbeat";
    pub const BOOGIE: &'static str = "boogie";
    pub const SHUFFLE: &'static str = "shuffle";
    pub const SCRATCH: &'static str = "scratch";
    pub const ALL_DOWN: &'static str = "all_down";
    pub const ARENA: &'static str = "arena";
    pub const CHUG: &'static str = "chug";
    pub const GALLOP: &'static str = "gallop";
    pub const THRASH: &'static str = "thrash";
    pub const TREMOLO: &'static str = "tremolo";
    pub const CHIME: &'static str = "chime";
    pub const ROLL_UP: &'static str = "roll_up";
    pub const ROLL_DOWN: &'static str = "roll_down";
    pub const HELD: &'static str = "held";
    pub const SKANK: &'static str = "skank";
    pub const DISCO: &'static str = "disco";
    pub const PEDAL_RIFF: &'static str = "pedal_riff";
    pub const POWER_GROOVE: &'static str = "power_groove";
    pub const FIVE_BEAT: &'static str = "five_beat";
    pub const STRUM_AND_CLICK: &'static str = "strum_and_click";
    pub const SLOW_PICK: &'static str = "slow_pick";
    pub const FOUR_STOMPS: &'static str = "four_stomps";
}

/// When a generator starts its run over, a closed set: each knows the word a set's file writes it as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Restart {
    EveryClip,
    OnNewScene,
    WholeSong,
}

impl Restart {
    /// Every Restart, in the order a page offers them.
    pub const ALL: [Restart; 3] = [Restart::EveryClip, Restart::OnNewScene, Restart::WholeSong];

    /// The word a set's file writes the Restart as.
    pub const fn word(self) -> &'static str {
        match self {
            Restart::EveryClip => "every_clip",
            Restart::OnNewScene => "on_new_scene",
            Restart::WholeSong => "whole_song",
        }
    }

    /// The Restart a word of a set's file names, or None for a word that names none.
    pub fn named(word: &str) -> Option<Restart> {
        Restart::ALL
            .into_iter()
            .find(|restart| restart.word() == word)
    }
}

pub static RESTARTS: &[&str] = &[
    Restart::EveryClip.word(),
    Restart::OnNewScene.word(),
    Restart::WholeSong.word(),
];

pub const GENERATOR_RESTART: &str = "restart";

pub const GENERATOR_ENABLED: &str = "enabled";

pub struct AccompanimentSetting;

impl AccompanimentSetting {
    pub const RESTART: &'static str = "restart";
    pub const MODE: &'static str = "mode";
    pub const GUITAR_MODE: &'static str = "guitar_mode";
    pub const STYLE: &'static str = "style";
    pub const DIRECTION: &'static str = "direction";
    pub const SHAPE: &'static str = "shape";
    pub const TUNING: &'static str = "tuning";
    pub const POSITION: &'static str = "position";
    pub const CAPO: &'static str = "capo";
    pub const STRINGS: &'static str = "strings";
    pub const SINGLE_NOTES: &'static str = "single_notes";
    pub const COLOR: &'static str = "color";
    pub const STROKES: &'static str = "strokes";
    pub const BAR: &'static str = "bar";
    pub const ACCENTS: &'static str = "accents";
    pub const CELL: &'static str = "cell";
    pub const LET_RING: &'static str = "let_ring";
    pub const SPREAD: &'static str = "spread";
    pub const FADE: &'static str = "fade";
    pub const LOOSE_TIMING: &'static str = "loose_timing";
    pub const UPSTROKE: &'static str = "upstroke";
    pub const APPROACH: &'static str = "approach";
}

/// How an Accompaniment in keys/band mode plays each chord, a closed set of figures players build from a chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccompanimentStyle {
    AlbertiBass,
    ArpeggioDown,
    ArpeggioUp,
    ArpeggioUpAndDown,
    BalladQuarterChords,
    BlockChords,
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

impl AccompanimentStyle {
    /// Every style, in the order of their words.
    pub const ALL: [AccompanimentStyle; 17] = [
        AccompanimentStyle::AlbertiBass,
        AccompanimentStyle::ArpeggioDown,
        AccompanimentStyle::ArpeggioUp,
        AccompanimentStyle::ArpeggioUpAndDown,
        AccompanimentStyle::BalladQuarterChords,
        AccompanimentStyle::BlockChords,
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

    /// The word a set's file writes the style as.
    pub const fn word(self) -> &'static str {
        match self {
            AccompanimentStyle::AlbertiBass => "alberti_bass",
            AccompanimentStyle::ArpeggioDown => "arpeggio_down",
            AccompanimentStyle::ArpeggioUp => "arpeggio_up",
            AccompanimentStyle::ArpeggioUpAndDown => "arpeggio_up_and_down",
            AccompanimentStyle::BalladQuarterChords => "ballad_quarter_chords",
            AccompanimentStyle::BlockChords => "block_chords",
            AccompanimentStyle::BoomChick => "boom_chick",
            AccompanimentStyle::HammeredEighths => "hammered_eighths",
            AccompanimentStyle::OctaveBass => "octave_bass",
            AccompanimentStyle::OomPah => "oom_pah",
            AccompanimentStyle::Ostinato => "ostinato",
            AccompanimentStyle::PumpingEighths => "pumping_eighths",
            AccompanimentStyle::RockingBrokenChord => "rocking_broken_chord",
            AccompanimentStyle::ShellVoicing => "shell_voicing",
            AccompanimentStyle::Stride => "stride",
            AccompanimentStyle::TwoFeel => "two_feel",
            AccompanimentStyle::WalkingBass => "walking_bass",
        }
    }

    /// The style a word of a set's file names, or None for a word that names none.
    pub fn named(word: &str) -> Option<AccompanimentStyle> {
        AccompanimentStyle::ALL
            .into_iter()
            .find(|style| style.word() == word)
    }
}

pub struct Quality;

impl Quality {
    pub const MAJOR: &'static str = "major";
    pub const MINOR: &'static str = "minor";
    pub const DIMINISHED: &'static str = "diminished";
    pub const AUGMENTED: &'static str = "augmented";
}

pub struct Shape;

impl Shape {
    pub const DENSITY: &'static str = "density";
    pub const SWELL: &'static str = "swell";
    pub const ARTICULATE: &'static str = "articulate";
}

pub static SHAPES: &[&str] = &["density", "swell", "articulate"];

pub static PLACED_SHAPES: &[&str] = &["density", "articulate"];

pub struct ShapePart;

impl ShapePart {
    pub const START: &'static str = "start";
    pub const END: &'static str = "end";
    pub const OVER: &'static str = "over";
    pub const THEN: &'static str = "then";
}

pub static SHAPE_PARTS: &[&str] = &["start", "end", "over", "then"];

pub struct ShapeThen;

impl ShapeThen {
    pub const HOLD: &'static str = "hold";
    pub const REPEAT: &'static str = "repeat";
    pub const BOUNCE: &'static str = "bounce";
}

pub static SHAPE_THENS: &[&str] = &["hold", "repeat", "bounce"];

pub struct DriftVersion;

impl DriftVersion {
    pub const A: &'static str = "a";
    pub const B: &'static str = "b";
}

pub static DRIFT_VERSIONS: &[&str] = &["a", "b"];

pub struct DriftValue;

impl DriftValue {
    pub const VELOCITY: &'static str = "velocity";
    pub const PROBABILITY: &'static str = "probability";
    pub const DEGREE: &'static str = "degree";
    pub const DEGREE_RANDOM: &'static str = "degree_random";
    pub const SCALE: &'static str = "scale";
    pub const SCALE_PROBABILITY: &'static str = "scale_probability";
    pub const ROOT: &'static str = "root";
    pub const ROOT_PROBABILITY: &'static str = "root_probability";
}

pub const SHAPE_SETTING: &str = "{shape}_{part}";
