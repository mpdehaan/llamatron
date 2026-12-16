// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the person did, as the page reports it; the page never decides what an input means.

use llamatron_model::commands::command::Command;
use llamatron_session::navigation::KeyRegion;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::window::targets::UiTargetId;

/// One input: a key, a click or a drag on a target, a click on a region where nothing is to be clicked, text typed
/// into a target, an action chosen from the menu bar or a button, a file dropped on the window, a file chosen in the
/// system's chooser, the room the page's glass has for a drawing, or the window's close button.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum UiUserInput {
    Key(UiKeyStroke),
    Pointer(UiPointerPress),
    Region(UiRegionClick),
    Drag(UiDragStep),
    Text(UiTextEntry),
    Action(UiChosenAction),
    Dropped(UiDroppedFile),
    Chosen(UiChosenPath),
    Room(UiGlassRoom),
    Closing,
}

/// The room the page's glass has for a drawing, such as the piano roll, in its cells: the lines and the characters of
/// a line that show without scrolling, measured by the page whenever they change.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiGlassRoom {
    pub lines: u16,
    pub columns: u16,
}

/// An action chosen from the menu bar or pressed as a button.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiChosenAction {
    pub action: Command,
}

/// A key as the web engine names it, with the modifiers held, and whether it comes again from being held down.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiKeyStroke {
    pub key: String,
    pub modifiers: UiModifiers,
    pub is_held: bool,
}

/// Whether an arrow pressed at an area's edge goes on into the area beside it (1454 A): a fresh press does, from the
/// glass to the sidebar and back; a key held down stops at the edge, so that holding it never slides across.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiEdgeCrossing {
    Crosses,
    Stops,
}

impl UiKeyStroke {
    /// Whether the key, pressed at an area's edge, goes on into the area beside it.
    pub fn crossing(&self) -> UiEdgeCrossing {
        if self.is_held {
            UiEdgeCrossing::Stops
        } else {
            UiEdgeCrossing::Crosses
        }
    }
}

/// The modifier keys held with a key or a drag; Option is passed over, as the terminal passes it over.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct UiModifiers {
    pub shift: bool,
    pub control: bool,
    pub command: bool,
}

/// A click on a target: which button, one click or two, and on a drawing the character clicked.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPointerPress {
    pub target: UiTargetId,
    pub button: UiPointerButton,
    pub clicks: UiClickCount,
    pub cell: Option<UiGridCell>,
}

/// A character of a drawing, by its line from the drawing's top and its column from its left, both from 0.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiGridCell {
    pub line: u32,
    pub column: u32,
}

/// A click on a region that takes the keys, where nothing is to be clicked, such as a pattern's drawing: the keys go
/// to that region.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiRegionClick {
    pub region: UiKeyRegion,
}

/// The session's regions that take the keys, as the page names them.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiKeyRegion {
    Modes,
    Group,
    Filter,
    List,
    Page,
    TopBar,
    Foot,
    PageButtons,
}

/// Each of the session's regions with the name the page gives it.
const KEY_REGIONS: [(KeyRegion, UiKeyRegion); 8] = [
    (KeyRegion::Modes, UiKeyRegion::Modes),
    (KeyRegion::Group, UiKeyRegion::Group),
    (KeyRegion::Filter, UiKeyRegion::Filter),
    (KeyRegion::List, UiKeyRegion::List),
    (KeyRegion::Page, UiKeyRegion::Page),
    (KeyRegion::TopBar, UiKeyRegion::TopBar),
    (KeyRegion::Foot, UiKeyRegion::Foot),
    (KeyRegion::PageButtons, UiKeyRegion::PageButtons),
];

impl UiKeyRegion {
    /// The page's name of a session's region.
    pub fn of(region: KeyRegion) -> UiKeyRegion {
        KEY_REGIONS
            .iter()
            .find(|(each, _)| *each == region)
            .map_or(UiKeyRegion::Page, |(_, named)| *named)
    }

    /// The session's region the page names.
    pub fn region(self) -> KeyRegion {
        KEY_REGIONS
            .iter()
            .find(|(_, named)| *named == self)
            .map_or(KeyRegion::Page, |(region, _)| *region)
    }
}

/// The pointer's button: the main one, or the one that opens a menu.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiPointerButton {
    Main,
    Secondary,
}

/// One click, or two in quick succession.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiClickCount {
    Single,
    Double,
}

/// One step of a drag along a target: its phase, how far along the target's own track the pointer is (0 to 1 over the
/// track, beyond either end past it), the target under the pointer for a drop, the modifiers held, and on a drawing
/// the character under the pointer.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDragStep {
    pub target: UiTargetId,
    pub phase: UiDragPhase,
    pub fraction: f64,
    pub over: Option<UiTargetId>,
    pub modifiers: UiModifiers,
    pub cell: Option<UiGridCell>,
}

/// Where a drag is: begun, moving, let go, or called off.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiDragPhase {
    Start,
    Move,
    End,
    Cancel,
}

/// Text typed into a target's text box, taken with ENTER.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTextEntry {
    pub target: UiTargetId,
    pub text: String,
}

/// A file dropped on the window, by its path.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDroppedFile {
    pub path: String,
}

/// The file or folder chosen in the system's chooser, none where it was cancelled.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiChosenPath {
    pub path: Option<String>,
}
