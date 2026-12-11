// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a setting's value is described and checked: its kind, its limits, its choices, and the model's own checks.

/// A choice's value, or a setting's captured argument: text, a whole number, or a list of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plain {
    Text(&'static str),
    Whole(i64),
    Flag(bool),
    Null,
    List(&'static [Plain]),
}

/// One setting's description.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Described {
    Flag {
        error: &'static str,
    },
    Text {
        error: &'static str,
    },
    WholeNumber {
        lowest: Option<i64>,
        highest: Option<i64>,
        error: &'static str,
    },
    /// Left out of the file where nothing is chosen.
    Choice {
        choices: &'static [Plain],
        error: &'static str,
    },
    Checked {
        check: Check,
        arguments: &'static [Plain],
    },
}

/// What a setting's value is checked for, each named for what it checks; Anything is never refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    BuiltIns,
    ChainNames,
    Name,
    Number,
    TimeLength,
    TimeSignature,
    ProgressionChords,
    ProgressionRow,
    TensionsRow,
    GrabTrackName,
    PatternName,
    PatternNames,
    ClipScaleName,
    DriftRoot,
    DriftScaleName,
    GrooveChoice,
    GuitarAccents,
    GuitarBar,
    Keyswitches,
    MusicianBySection,
    ScaleKind,
    ScaleRoot,
    SceneScaleName,
    Version,
    Anything,
    SongGrooveName,
    PreviewInstrument,
    SongScaleName,
    WizardChoices,
    Glide,
    StepRow,
    ResetDraws,
    Mixer,
    Mixers,
}
