// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the person is in the sidebar.

use crate::description::sidebar::UiModeId;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiKeyRegion;

/// What the sidebar's rows are described from: its mode, the place of its group and the text of its filter.
pub type UiSidebarShown = (Option<UiModeId>, usize, String);

/// The sidebar's mode, none until one is chosen; which of its groups the list shows; the row its cursor is on, none
/// until it is put on one; the text its list is filtered by; and which of its mode icons (the modes, then the buttons
/// among them) the cursor of the icons is on, where it stays while the keys are elsewhere; which of its foot's buttons
/// the keys' cursor is on there, counted from the first; the part of the sidebar the keys were last in, where Left
/// from the page's left edge brings them back to; and whether the arrows on its list show each row's page, as they do
/// after a click in the sidebar until the keys leave it.
pub struct UiSidebarState {
    pub mode: Option<UiModeId>,
    pub group: usize,
    pub cursor: Option<UiCursorPlace>,
    pub filter: String,
    pub mode_cursor: usize,
    pub foot_cursor: usize,
    pub region: UiKeyRegion,
    pub is_browsing: bool,
}

/// The sidebar as the window opens: no mode chosen yet, the keys coming back to its list.
impl Default for UiSidebarState {
    fn default() -> UiSidebarState {
        UiSidebarState {
            mode: None,
            group: 0,
            cursor: None,
            filter: String::new(),
            mode_cursor: 0,
            foot_cursor: 0,
            region: UiKeyRegion::List,
            is_browsing: false,
        }
    }
}

impl UiSidebarState {
    /// Show a mode, its first group's list, no row chosen.
    pub fn choose_mode(&mut self, mode: UiModeId) {
        self.mode = Some(mode);
        self.group = 0;
        self.cursor = None;
    }

    /// What the sidebar's rows are described from now.
    pub fn shown(&self) -> UiSidebarShown {
        (self.mode, self.group, self.filter.clone())
    }

    /// Show a group's list, no row chosen.
    pub fn show_group(&mut self, group: usize) {
        self.group = group;
        self.cursor = None;
    }
}
