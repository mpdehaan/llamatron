// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How an Accompaniment's guitar plays its chords: the order a strum runs across the strings, the tuning of its open
//! strings, what it plays for a single note written alone, the color it gives each chord and how it approaches one.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use crate::file::constants::file_format::{
    ApproachWords, ChordColorWords, SingleNotesWords, StrumDirectionWords, TuningWords,
};

/// The order a strum runs across the strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrumDirection {
    /// Down on a beat, up between.
    ByTheBeat,
    /// Low to high.
    Down,
    /// High to low.
    Up,
    /// Down and up in turn, from the run's first chord.
    DownUp,
}

impl ClosedSet for StrumDirection {
    const ALL: &'static [StrumDirection] = &[
        StrumDirection::ByTheBeat,
        StrumDirection::Down,
        StrumDirection::Up,
        StrumDirection::DownUp,
    ];
    const WORDS: &'static [&'static str] = &[
        StrumDirectionWords::BY_THE_BEAT,
        StrumDirectionWords::DOWN,
        StrumDirectionWords::UP,
        StrumDirectionWords::DOWN_UP,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The tuning of a guitar's open strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuitarTuning {
    Standard,
    DropD,
    OpenG,
    OpenD,
    Dadgad,
}

impl ClosedSet for GuitarTuning {
    const ALL: &'static [GuitarTuning] = &[
        GuitarTuning::Standard,
        GuitarTuning::DropD,
        GuitarTuning::OpenG,
        GuitarTuning::OpenD,
        GuitarTuning::Dadgad,
    ];
    const WORDS: &'static [&'static str] = &[
        TuningWords::STANDARD,
        TuningWords::DROP_D,
        TuningWords::OPEN_G,
        TuningWords::OPEN_D,
        TuningWords::DADGAD,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// What a guitar plays for a single note written alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingleNotes {
    /// The note as written.
    Leave,
    PowerChord,
    /// The scale's triad on the note.
    ScaleChord,
    Octave,
    /// The scale's third above the note.
    ThirdAbove,
    /// The note with the fourth below it.
    DoubleStop,
}

impl ClosedSet for SingleNotes {
    const ALL: &'static [SingleNotes] = &[
        SingleNotes::Leave,
        SingleNotes::PowerChord,
        SingleNotes::ScaleChord,
        SingleNotes::Octave,
        SingleNotes::ThirdAbove,
        SingleNotes::DoubleStop,
    ];
    const WORDS: &'static [&'static str] = &[
        SingleNotesWords::LEAVE,
        SingleNotesWords::POWER_CHORD,
        SingleNotesWords::SCALE_CHORD,
        SingleNotesWords::OCTAVE,
        SingleNotesWords::THIRD_ABOVE,
        SingleNotesWords::DOUBLE_STOP,
    ];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(SingleNotesWords::LEAVE);
}

/// The color a guitar gives each chord: a ninth added, or its third moved or left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordColor {
    AsWritten,
    Add9,
    Sus2,
    Sus4,
    NoThird,
}

impl ClosedSet for ChordColor {
    const ALL: &'static [ChordColor] = &[
        ChordColor::AsWritten,
        ChordColor::Add9,
        ChordColor::Sus2,
        ChordColor::Sus4,
        ChordColor::NoThird,
    ];
    const WORDS: &'static [&'static str] = &[
        ChordColorWords::AS_WRITTEN,
        ChordColorWords::ADD_9,
        ChordColorWords::SUS_2,
        ChordColorWords::SUS_4,
        ChordColorWords::NO_THIRD,
    ];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(ChordColorWords::AS_WRITTEN);
}

/// How a guitar approaches each chord: not at all, or from a fret below or above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approach {
    Off,
    FromBelow,
    FromAbove,
}

impl ClosedSet for Approach {
    const ALL: &'static [Approach] = &[Approach::Off, Approach::FromBelow, Approach::FromAbove];
    const WORDS: &'static [&'static str] =
        &[ApproachWords::OFF, ApproachWords::FROM_BELOW, ApproachWords::FROM_ABOVE];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(ApproachWords::OFF);
}
