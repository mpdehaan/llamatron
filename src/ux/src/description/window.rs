// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The whole window's description, one optional part a region, the key legend at the glass's foot among them, and
//! the system's Edit items llamatron takes.

use serde::Serialize;
use ts_rs::TS;

use crate::actions::UiActionId;
use crate::description::boot::UiBootDescription;
use crate::description::info_bar::UiInfoBarDescription;
use crate::description::legend::UiKeyLegend;
use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiSidebarDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::description::top_bar::UiTopBarDescription;

/// What the window shows now. A region the same as when it was last described is left out, and the page drops a
/// description whose revision is older than the last it applied. The system's Edit items that llamatron takes where
/// no text box has the caret, those whose action applies, come whole every time: the system asks the page whether
/// each is greyed, and the page answers from them. The first description alone carries the boot the page plays as the
/// window turns on.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiWindowDescription {
    /// A number in the page's JSON, which `ts-rs` would otherwise type as a `bigint`.
    #[ts(type = "number")]
    pub revision: u64,
    pub top_bar: Option<UiTopBarDescription>,
    pub sidebar: Option<UiSidebarDescription>,
    pub page: Option<UiPageDescription>,
    pub subwindow: Option<UiSubwindowDescription>,
    pub info_bar: Option<UiInfoBarDescription>,
    pub legend: Option<UiKeyLegend>,
    pub system_items_taken: Vec<UiActionId>,
    pub boot: Option<UiBootDescription>,
}
