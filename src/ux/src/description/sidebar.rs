// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar, always beside the page.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::artwork::Artwork;
use llamatron_model::pages::page::PageGroup;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::KeyRegion;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::description::list::UiListDescription;
use crate::description::window::UiCursorRegion;
use crate::window::targets::UiTargetId;

/// The sidebar: the part of it the keys are in, none while they are elsewhere; its modes, with the icon the icons'
/// cursor is on; the box its list is filtered by, what that box shows while it is empty and the most characters it
/// takes, the list, and at its foot the mode's buttons, the one the keys' cursor is on while the keys are there.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSidebarDescription {
    pub keys_in: Option<KeyRegion>,
    pub modes: Vec<UiSidebarMode>,
    pub mode_cursor: usize,
    pub filter: UiTargetId,
    pub filter_placeholder: String,
    pub filter_longest: u32,
    pub list: UiListDescription,
    pub buttons: Vec<UiBarButton>,
    pub foot_cursor: Option<Command>,
}

/// What of the sidebar moves as the keys move in it, sent alone where nothing else of it changed since it was last
/// described, so that the page puts it on the sidebar it shows without the sidebar sent again: the part the keys are
/// in, the icons' cursor, the list's cursor and the row whose page is shown, the foot's buttons, which follow the row
/// under the cursor, and the one of them the keys' cursor is on.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiSidebarCursor {
    pub keys_in: Option<KeyRegion>,
    pub mode_cursor: usize,
    pub cursor: Option<UiTargetId>,
    pub chosen: Option<UiTargetId>,
    pub buttons: Vec<UiBarButton>,
    pub foot_cursor: Option<Command>,
}

impl UiCursorRegion for UiSidebarDescription {
    type Cursor = UiSidebarCursor;

    fn cursor_part(&self) -> UiSidebarCursor {
        UiSidebarCursor {
            keys_in: self.keys_in,
            mode_cursor: self.mode_cursor,
            cursor: self.list.cursor,
            chosen: self.list.chosen,
            buttons: self.buttons.clone(),
            foot_cursor: self.foot_cursor,
        }
    }

    fn set_cursor_part(&mut self, cursor: UiSidebarCursor) {
        self.keys_in = cursor.keys_in;
        self.mode_cursor = cursor.mode_cursor;
        self.list.cursor = cursor.cursor;
        self.list.chosen = cursor.chosen;
        self.buttons = cursor.buttons;
        self.foot_cursor = cursor.foot_cursor;
    }
}

/// How many mode icons stand in a row, as the page lays them out (one row of the six modes; the page's
/// `--modes-a-row`), so that Up and Down move the icons' cursor a row.
pub const MODES_A_ROW: isize = 6;

/// One of the sidebar's modes: which it is, its icon, its name, what it says under the pointer (its name and the key that
/// opens its page), whether it is the mode shown, the color of the pages it lists,
/// which its icon is drawn in, and the picture printed under the sidebar's glass while it is shown.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSidebarMode {
    pub target: UiTargetId,
    pub id: SidebarMode,
    pub icon: Icon,
    pub title: String,
    pub hint: String,
    pub is_chosen: bool,
    pub color: PageGroup,
    pub artwork: Artwork,
}
