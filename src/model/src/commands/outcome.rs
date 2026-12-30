// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an operation gives once applied, for a front end to show and carry out: where the focus goes after, a line for
//! the status, a notice, and a request only the program can carry out.

use llamatron_core::editing::refused::Refused;

use crate::commands::dialog::Dialog;
use crate::objects::ids::{SceneId, TrackId};
use crate::pages::lists::ListRowId;

/// An operation's outcome: where the focus goes after it, a line for the status, a notice that must not be missed, the
/// item of a list it renamed, which every page open on it follows, what it asks the program to do, and the note whose
/// pitch it wrote, by the step of the pattern shown it starts on, to be heard once, where it gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub focus_after: Option<FocusAfter>,
    pub status: Option<Status>,
    pub notice: Option<Dialog>,
    pub renamed: Option<Renamed>,
    pub request: Option<ProgramRequest>,
    pub heard_note: Option<usize>,
}

/// What a person leaves the set for, which waits until the set is saved: the program quitting, a new set started, or a
/// set file opened, by its path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AfterSaving {
    Quit,
    NewSet,
    Open(String),
}

impl AfterSaving {
    /// The same asked of the program now.
    pub fn into_request(self) -> ProgramRequest {
        match self {
            AfterSaving::Quit => ProgramRequest::Quit,
            AfterSaving::NewSet => ProgramRequest::NewSet,
            AfterSaving::Open(path) => ProgramRequest::Open(path),
        }
    }
}

/// What only the program can do, asked of it by an operation once applied: the dialog that asks for a file opened, for
/// the file the set is saved in, a set file to open, a MIDI file to import, or what an export of a kind writes, by the
/// kind's key; what that dialog is open for written at a path; the set written to its own file; the set marked saved,
/// its file containing it as it is now; quitting, a new set started, or a set file opened, by its path, at once or once
/// the set is saved; a song of the set turned to, by its name; and, asked by a command, the box switched off, the
/// glass's next color, its type a size larger or smaller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgramRequest {
    PowerOff,
    ChooseSetFile,
    ChooseMidiFile,
    NextGlassColor,
    LargerType,
    SmallerType,
    ChooseSavePath,
    Write,
    WriteTo(String),
    MarkSaved,
    Quit,
    SaveThen(AfterSaving),
    TurnToSong(String),
    NewSet,
    Open(String),
    Export(&'static str),
}

/// Where the focus goes after an operation: a step of the pattern it changed, counted from 0, so that it stays on the
/// same note; the top of the pattern's rows, where it replaced them all; a scene's or a track's header on Arrange, or
/// the cell of a scene and a track; the song's own cell there, where no track is left; a row of the sidebar's list, by its item's name; a new item's row
/// there, its page opened; the heading of a group of patterns in the sidebar's list, by the group's name; Arrange of the song turned to; a new pattern's page opened; or a row of the list on
/// the page shown, by its identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FocusAfter {
    Step(usize),
    Top,
    Scene(SceneId),
    Track(TrackId),
    Clip { scene: SceneId, track: TrackId },
    Song,
    SidebarRow(String),
    NewRow(String),
    GroupHeading(String),
    Arrange,
    Pattern(String),
    PageRow(ListRowId),
}

/// An item of a section of the set renamed: its section, its old name and its new one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renamed {
    pub section: &'static str,
    pub old: String,
    pub new: String,
}

/// A line for the status: what the change did, or a part of it refused though the rest was made, which is lit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Told(String),
    Refusal(Refused),
}

impl Outcome {
    /// The outcome moving the focus.
    pub fn at(focus_after: FocusAfter) -> Outcome {
        Outcome { focus_after: Some(focus_after), ..Outcome::default() }
    }

    /// The outcome moving the focus to a step, where it gives one.
    pub fn at_step(step: Option<usize>) -> Outcome {
        Outcome { focus_after: step.map(FocusAfter::Step), ..Outcome::default() }
    }

    /// The outcome hearing a note once by the step it starts on, where it gives one.
    pub fn hearing(step: Option<usize>) -> Outcome {
        Outcome { heard_note: step, ..Outcome::default() }
    }

    /// The outcome asking the program to do something.
    pub fn requesting(request: ProgramRequest) -> Outcome {
        Outcome { request: Some(request), ..Outcome::default() }
    }

    /// The outcome giving a notice, its title over its lines.
    pub fn with_notice(title: &str, lines: Vec<String>) -> Outcome {
        Outcome { notice: Some(Dialog::notice(title, lines)), ..Outcome::default() }
    }
}
