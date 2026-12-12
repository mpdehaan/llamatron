// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar, always beside the page.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::BarButton;
use crate::description::details::PageColor;
use crate::description::list::ListDescription;
use crate::window::input::KeyRegion;
use crate::window::targets::TargetId;

/// The sidebar: the part of it the keys are in, none while they are on the page; its modes and the buttons among
/// their icons, with the icon the icons' cursor is on (counted over the modes, then the buttons); the box its list is
/// filtered by, the list, and at its foot the group its list shows where the mode has groups and the mode's buttons.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SidebarDescription {
    pub keys_in: Option<KeyRegion>,
    pub modes: Vec<SidebarMode>,
    pub mode_buttons: Vec<BarButton>,
    pub mode_cursor: usize,
    pub filter: TargetId,
    pub list: ListDescription,
    pub group: Option<ButtonDescription>,
    pub buttons: Vec<BarButton>,
}

/// How many mode icons stand in a row, as the page lays them out (answer 1121: two rows of four; the page's
/// `--modes-a-row`), so that Up and Down move the icons' cursor a row.
pub const MODES_A_ROW: isize = 4;

/// One of the sidebar's modes: which it is, its name, what it says under the pointer (its name and the key the
/// tracker's main screen opens its page with), whether it is the mode shown, and the color of the pages it lists,
/// which its icon is drawn in.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SidebarMode {
    pub target: TargetId,
    pub id: ModeId,
    pub title: String,
    pub hint: String,
    pub is_chosen: bool,
    pub color: PageColor,
}

/// Every mode of the sidebar, by the name a front end finds its icon by.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeId {
    Song,
    Scales,
    Patterns,
    Grooves,
    Mixers,
    Generators,
    Draws,
}

impl ModeId {
    /// The color of the pages the mode lists.
    pub fn color(self) -> PageColor {
        match self {
            ModeId::Song => PageColor::Songs,
            ModeId::Scales => PageColor::Scales,
            ModeId::Patterns => PageColor::Patterns,
            ModeId::Grooves => PageColor::Grooves,
            ModeId::Mixers => PageColor::Mixers,
            ModeId::Generators => PageColor::Generators,
            ModeId::Draws => PageColor::Draws,
        }
    }
}

/// A button: what it says, and what it says under the pointer.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ButtonDescription {
    pub target: TargetId,
    pub title: String,
    pub hint: String,
}
