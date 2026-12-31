// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators: their kinds, their shared settings, and each kind's own settings and the values they take.

use crate::objects::generators::constants::generators;
use crate::objects::generators::timing::TimingPart;

/// A kind of generator, a closed set: each knows the word a set's file writes it as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeneratorKind {
    Accompaniment,
    Arp,
    Chords,
    Timing(TimingPart),
}

impl GeneratorKind {
    /// Every kind, in the order of their words.
    pub const ALL: [GeneratorKind; 7] = [
        GeneratorKind::Accompaniment,
        GeneratorKind::Arp,
        GeneratorKind::Chords,
        GeneratorKind::Timing(TimingPart::Drag),
        GeneratorKind::Timing(TimingPart::Glide),
        GeneratorKind::Timing(TimingPart::Rush),
        GeneratorKind::Timing(TimingPart::Shorten),
    ];

    /// The word a set's file writes the kind as.
    pub fn word(self) -> &'static str {
        match self {
            GeneratorKind::Accompaniment => generators::ACCOMPANIMENT,
            GeneratorKind::Arp => generators::ARP,
            GeneratorKind::Chords => generators::CHORDS,
            GeneratorKind::Timing(part) => part.word(),
        }
    }

    /// The kind a word of a set's file names, or None for a word that names no kind.
    pub fn named(word: &str) -> Option<GeneratorKind> {
        GeneratorKind::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

pub(crate) struct StrumDirectionWords;

impl StrumDirectionWords {
    pub(crate) const BY_THE_BEAT: &'static str = "by_the_beat";
    pub(crate) const DOWN: &'static str = "down";
    pub(crate) const UP: &'static str = "up";
    pub(crate) const DOWN_UP: &'static str = "down_up";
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
    pub const STAB: &'static str = "stab";
    pub const MUTED_BASS: &'static str = "muted_bass";
    pub const SQUEAL: &'static str = "squeal";
    pub const ALT_BASS: &'static str = "alt_bass";
    pub const STRING_1: &'static str = "string_1";
    pub const STRING_2: &'static str = "string_2";
    pub const STRING_3: &'static str = "string_3";
    pub const STRING_4: &'static str = "string_4";
}

pub const GENERATOR_ENABLED: &str = "enabled";

pub struct AccompanimentWords;

impl AccompanimentWords {
    pub(crate) const CHORDS: &'static str = "chords";
    pub(crate) const STROKES: &'static str = "strokes";
    pub(crate) const STRUM: &'static str = "strum";
    pub(crate) const KEYS_BAND: &'static str = "keys_band";
    pub const MODE: &'static str = "mode";
    pub const STYLE: &'static str = "style";
    pub const DIRECTION: &'static str = "direction";
    pub(crate) const TUNING: &'static str = "tuning";
    pub(crate) const POSITION: &'static str = "position";
    pub(crate) const CAPO: &'static str = "capo";
    pub(crate) const STRINGS: &'static str = "strings";
    pub const SINGLE_NOTES: &'static str = "single_notes";
    pub(crate) const COLOR: &'static str = "color";
    pub(crate) const BAR: &'static str = "bar";
    pub(crate) const ACCENTS: &'static str = "accents";
    pub(crate) const CELL: &'static str = "cell";
    pub(crate) const LET_RING: &'static str = "let_ring";
    pub(crate) const SPREAD: &'static str = "spread";
    pub(crate) const FADE: &'static str = "fade";
    pub(crate) const LOOSE_TIMING: &'static str = "loose_timing";
    pub(crate) const UPSTROKE: &'static str = "upstroke";
    pub(crate) const APPROACH: &'static str = "approach";
    pub(crate) const FIGURE_BARS: &'static str = "figure_bars";
    pub(crate) const SUBDIVISION: &'static str = "subdivision";
    pub(crate) const LEAD_IN: &'static str = "lead_in";
    pub(crate) const CHORD_NOTES: &'static str = "chord_notes";
    pub(crate) const VOICING: &'static str = "voicing";
    pub(crate) const FOLLOWS: &'static str = "follows";
    pub(crate) const LOW_NOTES: &'static str = "low_notes";
    pub(crate) const LOWEST_NOTE: &'static str = "lowest_note";
    pub(crate) const HIGHEST_NOTE: &'static str = "highest_note";
    pub(crate) const LOWEST_THIRD: &'static str = "lowest_third";
}

pub(crate) struct FigureWords;

impl FigureWords {
    pub(crate) const EIGHTHS: &'static str = "eighths";
    pub(crate) const SIXTEENTHS: &'static str = "sixteenths";
    pub(crate) const TRIPLETS: &'static str = "triplets";
    pub(crate) const OFF: &'static str = "off";
    pub(crate) const HALF_STEP: &'static str = "half_step";
    pub(crate) const SCALE_STEP: &'static str = "scale_step";
    pub(crate) const RUN: &'static str = "run";
    pub(crate) const TWO: &'static str = "two";
    pub(crate) const THREE: &'static str = "three";
    pub(crate) const SEVENTH: &'static str = "seventh";
    pub(crate) const NINTH: &'static str = "ninth";
    pub(crate) const FROM_ROOT: &'static str = "from_root";
    pub(crate) const NEAREST: &'static str = "nearest";
    pub(crate) const CHORD: &'static str = "chord";
    pub(crate) const KEY: &'static str = "key";
    pub(crate) const PLAYED: &'static str = "played";
    pub(crate) const LEFT_OUT: &'static str = "left_out";
    pub(crate) const SCALE_STEPS: &'static str = "scale_steps";
    pub(crate) const HALF_STEPS: &'static str = "half_steps";
}

/// Each style's word, name and figure are its row in `objects/generators/figures`.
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
    OomPah,
    Ostinato,
    RockingBrokenChord,
    ShellVoicing,
    Stride,
    ChordWholeNotes,
    ChordHalfNotes,
    ChordHighWholeNotes,
    ChordQuarterNotes,
    ChordAccentedEighths,
    ChordHighEighths,
    Chord332,
    ChordAnticipated,
    ChordBeat1,
    ChordOffbeatStabs,
    RiffSingleNotes,
    RiffWithChordAnswer,
    TripletChords,
    SixteenthStabs,
    ChordAndEcho,
    FifthsAndSixths,
    OctaveWalk,
    Charleston,
    WideArpeggio,
    SplitHands,
    LowBeatsHighOffbeats,
    FourthToThird,
    NeighborChord,
    FunkStabs,
    RollingSixteenths,
    OctaveBass,
    PumpingEighths,
    TwoFeel,
    WalkingBass,
    BassWholeNotes,
    BassHalfNotes,
    BassDottedQuarters,
    BassWithPickups,
    BassRisingToOctave,
    BassRootFifthSixth,
    BassQuarterNotes,
    BassAscendingQuarters,
    BassDescendingQuarters,
    BassAccentedEighths,
    BassEighthsWithOctave,
    BassEvenOctaves,
    BassEighthsUpAndDown,
    BassUpToFifth,
    BassUpToOctave,
    BassLockedToKick,
    BassFunk,
    BassBallad,
    AnticipatedBass,
    BassSixteenths,
    BassSixteenthsWithOctaves,
    BassGallop,
    BassOffbeatEighths,
    BassAfterKick,
    BassLowWholeNotes,
    Bass332,
    TwoBarWalk,
    TwoBarWalkInEighths,
    TripletWalk,
    RootsWithRuns,
    RunInBar4,
    OctaveRiff,
    TwoBarFunk,
    HornsIntoBeat3,
    HornsIntoBeat4,
    BackgroundRiff,
    CallAndResponse,
    TwoBarStabs,
    TwoBarRiff,
    Repeated332,
    HighOctaves,
    HighNote,
    RootAndFifth,
    LeadEndOfPhrase,
    LeadRising,
    LeadFalling,
    LeadShortPickup,
}

pub struct ChordQualityWords;

impl ChordQualityWords {
    pub const MAJOR: &'static str = "major";
    pub const MINOR: &'static str = "minor";
    pub const DIMINISHED: &'static str = "diminished";
    pub const AUGMENTED: &'static str = "augmented";
}
