// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the person is in the sidebar.

use crate::description::sidebar::ModeId;
use crate::window::cursor_place::CursorPlace;

/// The sidebar's mode, none until one is chosen; which of its groups the list shows; the row its cursor is on, none
/// until it is put on one; the text its list is filtered by; and which of its mode icons (the modes, then the buttons
/// among them) the cursor of the icons is on, where it stays while the keys are elsewhere.
#[derive(Default)]
pub struct SidebarState {
    pub mode: Option<ModeId>,
    pub group: usize,
    pub cursor: Option<CursorPlace>,
    pub filter: String,
    pub mode_cursor: usize,
}

impl SidebarState {
    /// Show a mode, its first group's list, the cursor on its first row.
    pub fn choose_mode(&mut self, mode: ModeId) {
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
