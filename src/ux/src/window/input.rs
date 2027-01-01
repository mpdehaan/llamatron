// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the person did, as the page reports it; the page never decides what an input means.

use llamatron_drawing::drawn::DOTS_ACROSS;
use llamatron_model::commands::command::Command;
use llamatron_session::navigation::KeyRegion;
use serde::Deserialize;
use ts_rs::TS;

use crate::window::targets::UiTargetId;

/// One input: a key, a click or a drag on a target, a press outside the window of settings open, sent before what the
/// press does itself, a click on a region where nothing is to be clicked, the region of a button clicked, sent before
/// the button's action, text typed into a target, an action chosen from the menu bar or a button, the second click of a
/// double click on a button, its first having chosen its action, a click on an entry of the legend, a file dropped on
/// the window, the room the page's glass has for a drawing, the room of the patterns' tiles in their window, the rows of a
/// drawing scrolled by the wheel or by its scroll bar, or the window's close button.
#[derive(Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum UiUserInput {
    Key(UiKeyStroke),
    Pointer(UiPointerPress),
    Outside(UiOutsidePress),
    Region(UiRegionClick),
    ButtonRegion(UiRegionClick),
    Drag(UiDragStep),
    Text(UiTextEntry),
    Action(UiChosenAction),
    SecondClick(UiChosenAction),
    Legend(UiLegendClick),
    Dropped(UiDroppedFile),
    Room(UiGlassRoom),
    TopBarRoom(UiTopBarRoom),
    TilesRoom(UiTilesRoom),
    Rows(UiRowsScroll),
    Closing,
}

impl UiUserInput {
    /// Whether the input is a press of the pointer on the glass, rather than on a button of a bar or an entry of the
    /// legend, wherever either stands.
    pub fn is_press_on_glass(&self) -> bool {
        match self {
            UiUserInput::Pointer(_) | UiUserInput::Region(_) => true,
            UiUserInput::Drag(step) => step.phase == UiDragPhase::Start,
            _ => false,
        }
    }

    /// Whether the input is a measure the page took of its room, which no person made, so that it leaves the status and
    /// a first click as they were.
    pub fn is_measure(&self) -> bool {
        matches!(
            self,
            UiUserInput::Room(_) | UiUserInput::TopBarRoom(_) | UiUserInput::TilesRoom(_)
        )
    }
}

/// How many columns of tiles the window of the patterns shows, measured as it opens and whenever that changes.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiTilesRoom {
    pub columns: u16,
}

/// Whether the window is wide enough for the top bar to show the program's own buttons, told by the page as it opens
/// and whenever that changes.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiTopBarRoom {
    pub has_program_buttons: bool,
}

/// The room the page's glass has for a drawing, such as the piano roll, in its cells: the rows of notes and the lines of
/// text, each a height of its own, and the characters of a line that show without scrolling; and the characters of a line
/// of the fields over it, whose type is smaller where the type is large. The page measures them whenever they change.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiGlassRoom {
    pub note_rows: u16,
    pub text_lines: u16,
    pub columns: u16,
    pub field_columns: u16,
}

/// The rows of the page's drawing scrolled by the wheel or by its scroll bar: the first row to show, counted from 0.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiRowsScroll {
    pub first: u32,
}

/// An action chosen from the menu bar or pressed as a button.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiChosenAction {
    pub action: Command,
}

/// A click on an entry of the legend, or the second click of a double click on it.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLegendClick {
    pub action: Command,
    pub clicks: UiClickCount,
}

/// A press of the pointer outside the window of settings open, with the action of the button it is on, where it is on
/// one.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiOutsidePress {
    pub button_action: Option<Command>,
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

/// A character of a drawing, by its line from the drawing's top and its column from its left, both from 0, and the dot
/// across inside the character, from its left.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiGridCell {
    pub line: u32,
    pub column: u32,
    pub dot: u32,
}

impl UiGridCell {
    /// The character at a line and a column, from its left dot.
    pub const fn new(line: u32, column: u32) -> UiGridCell {
        UiGridCell { line, column, dot: 0 }
    }

    /// The dot across from the drawing's left.
    pub fn x(self) -> u32 {
        self.column * DOTS_ACROSS + self.dot
    }
}

/// A click on a region that takes the keys, where nothing is to be clicked, such as a pattern's drawing, or on a button
/// in it: the keys go to that region.
#[derive(Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiRegionClick {
    pub region: KeyRegion,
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

impl UiDragPhase {
    /// Whether the button is no longer down after it.
    pub(crate) fn ends_press(self) -> bool {
        matches!(self, UiDragPhase::End | UiDragPhase::Cancel)
    }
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
