// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar, always beside the page.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::list::ListDescription;
use crate::window::targets::TargetId;

/// The sidebar: its modes as letters with their names, the group its list shows where the mode has groups, the list,
/// and the buttons at its foot.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SidebarDescription {
    pub modes: Vec<SidebarMode>,
    pub group: Option<ButtonDescription>,
    pub list: ListDescription,
    pub buttons: Vec<ButtonDescription>,
}

/// One of the sidebar's modes: its letter, its name shown under the pointer, and whether it is the mode shown.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SidebarMode {
    pub target: TargetId,
    pub letter: String,
    pub title: String,
    pub is_chosen: bool,
}

/// A button: what it says.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ButtonDescription {
    pub target: TargetId,
    pub title: String,
}
