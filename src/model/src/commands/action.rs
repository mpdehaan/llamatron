// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a command does, as its definition declares it: one of the model's operations on what it acts on, a move of
//! where the person is, a request of what plays, a request only the program can carry out, a dialog opened, an edit of
//! what the cursor is on, or an answer to the dialog open.

use llamatron_core::editing::tab_name::TabName;

use crate::commands::operation::Operation;
use crate::commands::outcome::ProgramRequest;
use crate::pages::sidebar_modes::SidebarMode;

/// What a command does, Undo and Redo stepping the set's history; an object a person fills in before it changes the
/// set opened on a page of its own; its key pressed on what the cursor is on, which does with it what its kind does;
/// nothing yet, for a command not built yet.
#[derive(Clone)]
pub enum CommandAction {
    NotBuilt,
    Operation(&'static Operation, TargetKind),
    Navigate(Move),
    Playback(PlaybackRequest),
    HostRequest(ProgramRequest),
    OpenModal(Modal),
    OpenPending,
    Undo,
    Redo,
    Edit(EditRequest),
    PressHere,
    Answer(DialogAnswer),
}

/// What an operation a command runs acts on: the set's file; the current song; every kind of export offered; what
/// Arrange's cursor is on; the clips it points at (a cell's, a scene's, a track's, or on the corner the song's); the
/// track of the column it is in; the place of a new scene or a new track by where it is;
/// the track or scene whose header it is on; the item under a list's cursor; the group of patterns whose heading the
/// sidebar's list's cursor is on;
/// the part of a sound under the cursor; the instrument the Instrument page shown plays through; or the pending object
/// of the page shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    SetFile,
    Song,
    Exports,
    Arranged,
    ArrangedClips,
    ArrangedTrack,
    NewScene,
    NewTrack,
    ArrangeHeader,
    ListRow,
    GroupHeading,
    PartUnderCursor,
    ShownInstrument,
    Pending,
}

/// A move of where the person is: the topmost thing closed; every page over Arrange closed; the page of what the
/// cursor is on opened; the set's page opened or closed; the set's page opened on its Song tab; a sidebar mode chosen,
/// or the one whose icon is under its cursor; the mode before or after the one shown; the section under the cursor
/// opened or closed; the page's tab before or after the one shown, or what is shown scrolled up or down,
/// as the key pressed says; the row picked up carried up or down, as it says; the cursor put on the first
/// step of the pattern editor shown; the cursor put on the first thing of the region the keys are in, the one closest
/// to its upper left (3536 B).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Back,
    ToArrange,
    Jump,
    SetPage,
    SongPage,
    Mode(SidebarMode),
    ModeUnderCursor,
    PreviousMode,
    NextMode,
    Section,
    Tab,
    Scroll,
    CarriedRow,
    FirstStep,
    Home,
}

/// A request of what plays: the song played by where the person is, what the page shows listened to, everything
/// stopped, everything silenced, or the own window opened of the plugin the Instrument page shown plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackRequest {
    Play,
    Listen,
    Loop,
    Stop,
    Silence,
    OpenPlugin,
}

/// A dialog opened over the page: Help on a tab, the picker of the set's songs, the Keyswitch Map of the
/// instrument shown, or the settings of a new MIDI device or of the one that instrument plays through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modal {
    Help(TabName),
    Songs,
    KeyswitchMap,
    NewDevice,
    EditDevice,
}

/// An edit of what the cursor is on whose operation depends on where it stands, until the cursor's place is the
/// session's (C4): Cut, Copy, Paste and Delete; a toggle flipped; the track's Mute flipped; a new one made of
/// what the cursor is on; what the page shows renamed; a row of a clip's Patterns picked up, and dropped where it was
/// carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditRequest {
    Cut,
    Copy,
    Paste,
    Delete,
    Toggle,
    Mute,
    Add,
    Rename,
    PickUpRow,
    DropRow,
}

/// An answer to the dialog open: YES, NO, the thing it edits deleted or its latency measured, or the row under its cursor
/// chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAnswer {
    Yes,
    Delete,
    Measure,
    No,
    Choose,
}
