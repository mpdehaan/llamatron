// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the person is in the sidebar.

use crate::description::sidebar::UiModeId;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiKeyRegion;

/// The sidebar's mode, none until one is chosen; which of its groups the list shows; the row its cursor is on, none
/// until it is put on one; the text its list is filtered by; and which of its mode icons (the modes, then the buttons
/// among them) the cursor of the icons is on, where it stays while the keys are elsewhere; and the part of the sidebar
/// the keys were last in, where Left from the page's left edge brings them back to.
pub struct UiSidebarState {
    pub mode: Option<UiModeId>,
    pub group: usize,
    pub cursor: Option<UiCursorPlace>,
    pub filter: String,
    pub mode_cursor: usize,
    pub region: UiKeyRegion,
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
            region: UiKeyRegion::List,
        }
    }
}

impl UiSidebarState {
    /// Show a mode, its first group's list, the cursor on its first row.
    pub fn choose_mode(&mut self, mode: UiModeId) {
        self.mode = Some(mode);
        self.group = 0;
        self.cursor = None;
    }

    /// Show a group's list, the cursor on its first row.
    pub fn show_group(&mut self, group: usize) {
        self.group = group;
        self.cursor = None;
    }
}
