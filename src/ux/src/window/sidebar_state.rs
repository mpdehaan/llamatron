// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the person is in the sidebar.

use crate::window::cursor_place::CursorPlace;

/// The sidebar's mode, by its title, none until one is chosen; which of its groups the list shows; the row its cursor
/// is on, none until it is put on one; and the text its list is filtered by.
#[derive(Default)]
pub struct SidebarState {
    pub mode: Option<String>,
    pub group: usize,
    pub cursor: Option<CursorPlace>,
    pub filter: String,
}

impl SidebarState {
    /// Show a mode, its first group's list, the cursor on its first row.
    pub fn choose_mode(&mut self, mode: &str) {
        self.mode = Some(mode.to_string());
        self.group = 0;
        self.cursor = None;
    }

    /// Show the next group's list, the cursor on its first row.
    pub fn show_next_group(&mut self) {
        self.group += 1;
        self.cursor = None;
    }
}
