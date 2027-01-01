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

/// What a command does, Undo and Redo stepping the set's history; its key pressed on what the cursor is on, which does
/// with it what its kind does; nothing yet, for a command not built yet.
#[derive(Clone)]
pub enum CommandAction {
    NotBuilt,
    Operation(&'static Operation, TargetKind),
    Navigate(Move),
    Playback(PlaybackRequest),
    HostRequest(ProgramRequest),
    OpenModal(Modal),
    Undo,
    Redo,
    Edit(EditRequest),
    PressHere,
    Answer(DialogAnswer),
}

/// What an operation a command runs acts on: the set's file; the current song; every kind of export offered; what
/// Arrange's cursor is on; the clips it points at (a cell's, a scene's, a track's, or on the corner the song's); the
/// track of the column it is in; the place of a new scene or a new track by where it is; the track, scene or clip it is
/// on, or on the corner the song; the item under a list's cursor; the group of patterns whose heading the sidebar's
/// list's cursor is on; the part of a sound under the cursor; or the instrument that the track of the page shown plays.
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
    ArrangedItem,
    ListRow,
    GroupHeading,
    PartUnderCursor,
    ShownInstrument,
}

/// A move of where the person is: the topmost thing closed; every page over Arrange closed; the page of what the
/// cursor is on opened; the window Global opened or closed; the window of a tab of what the page on the glass shows, by
/// the tab's name, opened or closed; the set's page opened on the current song's first tab; a sidebar mode's list opened,
/// or closed where its button is pressed while it is open; the mode before or after the one shown; the section under the
/// cursor opened or closed; the page's tab before or after the one shown, or what is shown scrolled up or down, as the
/// key pressed says; the row picked up carried up or down, as it says; the cursor put on the first step of the pattern
/// editor shown; the cursor put on the first thing of the region the keys are in, the one closest to its upper left
/// (3536 B).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Back,
    ToArrange,
    Jump,
    Global,
    Window(TabName),
    SongPage,
    Mode(SidebarMode),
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
/// stopped, everything silenced, the own window opened of the plugin that the track of the page shown plays, or the
/// latency measured of the MIDI device that it plays through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackRequest {
    Play,
    Listen,
    Loop,
    Stop,
    Silence,
    OpenPlugin,
    MeasureLatency,
}

/// A dialog opened over the page: Help on a tab, the window of the set's songs or of its patterns, or the Keyswitch Map
/// of the instrument shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modal {
    Help(TabName),
    Songs,
    Patterns,
    KeyswitchMap,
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

/// An answer to the dialog open: YES, NO, a new folder made in the folder shown, or what is under its cursor chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAnswer {
    Yes,
    No,
    NewFolder,
    Choose,
}
