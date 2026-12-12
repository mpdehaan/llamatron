// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the person did, as the page reports it; the page never decides what an input means.

use serde::Deserialize;
use ts_rs::TS;

use crate::actions::ActionId;
use crate::window::targets::TargetId;

/// One input: a key, a click or a drag on a target, a click on a region where nothing is to be clicked, text typed
/// into a target, an action chosen from the menu bar or a button, a file dropped on the window, a file chosen in the
/// system's chooser, or the window's close button.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum UserInput {
    Key(KeyStroke),
    Pointer(PointerPress),
    Region(RegionClick),
    Drag(DragStep),
    Text(TextEntry),
    Action(ChosenAction),
    Dropped(DroppedFile),
    Chosen(ChosenPath),
    Closing,
}

/// An action chosen from the menu bar or pressed as a button.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChosenAction {
    pub action: ActionId,
}

/// A key as the web engine names it, the key's own name and its place on the keyboard, with the modifiers held.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct KeyStroke {
    pub key: String,
    pub code: String,
    pub modifiers: Modifiers,
}

/// The modifier keys held with a key, a click or a drag.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub command: bool,
}

/// A click on a target: which button, one click or two, and the modifiers held.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PointerPress {
    pub target: TargetId,
    pub button: PointerButton,
    pub clicks: ClickCount,
    pub modifiers: Modifiers,
}

/// A click on a region that takes the keys, where nothing is to be clicked, such as a pattern's drawing: the keys go
/// to that region.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RegionClick {
    pub region: KeyRegion,
}

/// The regions that take the keys: the sidebar's mode icons, the sidebar's list, or the page.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyRegion {
    Modes,
    Sidebar,
    Page,
}

impl KeyRegion {
    /// The region Shift+Tab moves the keys to, in a loop: the page, the mode icons, the list, the page again.
    pub fn next(self) -> KeyRegion {
        match self {
            KeyRegion::Page => KeyRegion::Modes,
            KeyRegion::Modes => KeyRegion::Sidebar,
            KeyRegion::Sidebar => KeyRegion::Page,
        }
    }
}

/// The pointer's button: the main one, or the one that opens a menu.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    Main,
    Secondary,
}

/// One click, or two in quick succession.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickCount {
    Single,
    Double,
}

/// One step of a drag along a target: its phase, how far along the target's own track the pointer is (0 to 1), how
/// many rows up or down it has moved, the target under the pointer for a drop, and the modifiers held.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DragStep {
    pub target: TargetId,
    pub phase: DragPhase,
    pub fraction: f64,
    pub rows: i32,
    pub over: Option<TargetId>,
    pub modifiers: Modifiers,
}

/// Where a drag is: begun, moving, let go, or called off.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    Start,
    Move,
    End,
    Cancel,
}

/// Text typed into a target's text box, taken with ENTER.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextEntry {
    pub target: TargetId,
    pub text: String,
}

/// A file dropped on the window, by its path.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DroppedFile {
    pub path: String,
}

/// The file or folder chosen in the system's chooser, none where it was cancelled.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChosenPath {
    pub path: Option<String>,
}
