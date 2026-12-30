// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar at the left of the page: the list of the mode shown.

use llamatron_model::commands::command::Command;
use llamatron_model::pages::artwork::Artwork;
use llamatron_session::navigation::KeyRegion;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::description::list::UiListDescription;
use crate::description::window::UiCursorRegion;
use crate::window::targets::UiTargetId;

/// The sidebar: the part of it the keys are in, none while they are elsewhere; whether it is open; the title of the mode
/// shown, over its list, the button beside the title, which closes the list as the mode's button in the top bar does, and
/// the picture printed behind the list; the box its list is filtered by, what that box shows while it is empty and the
/// most characters it takes, the list, and at its foot the mode's buttons, the one the keys' cursor is on while the keys
/// are there.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSidebarDescription {
    pub keys_in: Option<KeyRegion>,
    pub is_open: bool,
    pub title: String,
    pub close_button: UiBarButton,
    pub artwork: Artwork,
    pub filter: UiTargetId,
    pub filter_placeholder: String,
    pub filter_longest: u32,
    pub list: UiListDescription,
    pub buttons: Vec<UiBarButton>,
    pub foot_cursor: Option<Command>,
}

/// What of the sidebar moves as the keys move in it, sent alone where nothing else of it changed since it was last
/// described, so that the page puts it on the sidebar it shows without the sidebar sent again: the part the keys are
/// in, the list's cursor and the row whose page is shown, the foot's buttons, which follow the row
/// under the cursor, and the one of them the keys' cursor is on.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
pub struct UiSidebarCursor {
    pub keys_in: Option<KeyRegion>,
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
            cursor: self.list.cursor,
            chosen: self.list.chosen,
            buttons: self.buttons.clone(),
            foot_cursor: self.foot_cursor,
        }
    }

    fn set_cursor_part(&mut self, cursor: UiSidebarCursor) {
        self.keys_in = cursor.keys_in;
        self.list.cursor = cursor.cursor;
        self.list.chosen = cursor.chosen;
        self.buttons = cursor.buttons;
        self.foot_cursor = cursor.foot_cursor;
    }
}
