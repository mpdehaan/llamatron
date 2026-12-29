// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The whole window's description, one optional part a region, and the system's Edit items llamatron takes.

use std::collections::BTreeMap;

use llamatron_drawing::clip_picture::ClipPicture;
use llamatron_drawing::part_drawing::PartDrawing;
use llamatron_model::commands::command::Command;
use llamatron_session::status::StatusMessage;
use serde::Serialize;
use ts_rs::TS;

use crate::description::boot::UiBootDescription;
use crate::description::context_bar::UiContextBarDescription;
use crate::description::drag::UiDragDescription;
use crate::description::legend::UiLegendDescription;
use crate::description::page::{UiPageCursor, UiPageDescription};
use crate::description::sidebar::{UiSidebarCursor, UiSidebarDescription};
use crate::description::subwindow::UiSubwindowDescription;
use crate::description::top_bar::UiTopBarDescription;

/// How PgUp or PgDn scrolls what is shown: up or down, how far being the page's own; or, on a pattern's Grid, to the
/// section the cursor is in, from its heading.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiScroll {
    Up,
    Down,
    ToSection,
}

impl UiScroll {
    /// The way a step back or on goes.
    pub fn toward(by: isize) -> UiScroll {
        if by < 0 {
            UiScroll::Up
        } else {
            UiScroll::Down
        }
    }
}

/// What the window shows now. A region the same as when it was last described is left out, a page or a sidebar whose
/// cursor alone moved is sent as its cursor, and the page drops a
/// description whose revision is older than the last it applied. The system's Edit items that llamatron takes where
/// no text box has the caret, those whose action applies, come whole every time: the system asks the page whether
/// each is greyed, and the page answers from them. The first description alone carries the boot the page plays as the
/// window turns on, and the description after PgUp or PgDn alone the way what is shown scrolls. The drag under way
/// comes whole every time. The pictures of the patterns Arrange's clips show and of the parts of the
/// instrument shown come once each, and again only as each changes.
#[derive(Serialize, TS, Clone, Debug, Default, PartialEq)]
pub struct UiWindowDescription {
    /// A number in the page's JSON, which `ts-rs` would otherwise type as a `bigint`.
    #[ts(type = "number")]
    pub revision: u64,
    pub top_bar: Option<UiTopBarDescription>,
    pub sidebar: Option<UiSidebarDescription>,
    /// The sidebar's cursors and its foot's buttons where only they changed, the sidebar left out.
    pub sidebar_cursor: Option<UiSidebarCursor>,
    pub context_bar: Option<UiContextBarDescription>,
    pub page: Option<UiPageDescription>,
    /// The pictures Arrange's clips name that the page has not been given, by their patterns' names.
    pub clip_pictures: BTreeMap<String, ClipPicture>,
    /// What the tiles of the parts of the instrument shown show that the page has not been given, by the parts' keys.
    pub part_pictures: BTreeMap<String, PartDrawing>,
    /// The page's cursor where it alone moved, the page left out.
    pub page_cursor: Option<UiPageCursor>,
    pub legend: Option<UiLegendDescription>,
    pub subwindow: Option<UiSubwindowDescription>,
    pub status: Option<StatusMessage>,
    pub system_items_taken: Vec<Command>,
    /// The keys, by the web engine's names, that the window takes with Control or Command held wherever a text box
    /// has the caret; the menu bar takes every other Command chord.
    pub chord_keys: Vec<String>,
    pub boot: Option<UiBootDescription>,
    /// The way the page scrolls what stands in front, given once after the key; left out in every other description.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scroll: Option<UiScroll>,
    /// The drag under way, given whole every time; left out while nothing is dragged.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub drag: Option<UiDragDescription>,
}

/// A region with a part that moves while the rest of it stays, such as its cursor, which is sent alone where nothing
/// else of the region changed since it was last described.
pub trait UiCursorRegion {
    type Cursor: Clone + PartialEq;

    /// The part of the region that moves on its own.
    fn cursor_part(&self) -> Self::Cursor;

    /// Put the part that moves on its own where it is given.
    fn set_cursor_part(&mut self, cursor: Self::Cursor);
}
