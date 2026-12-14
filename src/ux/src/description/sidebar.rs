// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar, always beside the page.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::UiActionId;
use crate::description::button_bar::UiBarButton;
use crate::description::details::UiPageColor;
use crate::description::list::UiListDescription;
use crate::window::input::UiKeyRegion;
use crate::window::targets::UiTargetId;

/// The sidebar: the part of it the keys are in, none while they are elsewhere; its modes, with the icon the icons'
/// cursor is on; the box its list is filtered by and what that box shows while it is empty, the list, and at its foot
/// the group its list shows where the mode has groups and the mode's buttons, the one the keys' cursor is on while the
/// keys are there.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSidebarDescription {
    pub keys_in: Option<UiKeyRegion>,
    pub modes: Vec<UiSidebarMode>,
    pub mode_cursor: usize,
    pub filter: UiTargetId,
    pub filter_placeholder: String,
    pub list: UiListDescription,
    pub group: Option<UiButtonDescription>,
    pub buttons: Vec<UiBarButton>,
    pub foot_cursor: Option<UiActionId>,
}

/// How many mode icons stand in a row, as the page lays them out (one row of the six modes; the page's
/// `--modes-a-row`), so that Up and Down move the icons' cursor a row.
pub const MODES_A_ROW: isize = 6;

/// One of the sidebar's modes: which it is, its name, what it says under the pointer (its name and the key the
/// tracker's main screen opens its page with), whether it is the mode shown, and the color of the pages it lists,
/// which its icon is drawn in.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSidebarMode {
    pub target: UiTargetId,
    pub id: UiModeId,
    pub title: String,
    pub hint: String,
    pub is_chosen: bool,
    pub color: UiPageColor,
}

/// Every mode of the sidebar, by the name a front end finds its icon by.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiModeId {
    Scales,
    Patterns,
    Grooves,
    Mixers,
    Generators,
    Draws,
}

impl UiModeId {
    /// The color of the pages the mode lists.
    pub fn color(self) -> UiPageColor {
        match self {
            UiModeId::Scales => UiPageColor::Scales,
            UiModeId::Patterns => UiPageColor::Patterns,
            UiModeId::Grooves => UiPageColor::Grooves,
            UiModeId::Mixers => UiPageColor::Mixers,
            UiModeId::Generators => UiPageColor::Generators,
            UiModeId::Draws => UiPageColor::Draws,
        }
    }
}

/// A button: what it says, and what it says under the pointer.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiButtonDescription {
    pub target: UiTargetId,
    pub title: String,
    pub hint: String,
}
