// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Move mode for lists (LS2 in UX.md).

use llamatron_names::fill;
use llamatron_strings::{messages, named};

use crate::page_core::app::App;

#[derive(Clone, Copy, Default)]
pub(crate) struct MoveMode {
    is_carrying: bool,
    has_moved: bool,
}

impl MoveMode {
    pub(crate) fn is_carrying(&self) -> bool {
        self.is_carrying
    }

    pub(crate) fn pick_up(&mut self, app: &mut App, name: &str) {
        self.is_carrying = true;
        self.has_moved = false;
        say_carried(app, name);
    }

    /// Returns whether the row moved. The whole move is one undo step. A carry that does not move
    /// the row starts no step, so that the next one does not join an earlier edit.
    pub(crate) fn carry(&mut self, app: &mut App, change: impl FnOnce(&mut App) -> bool) -> bool {
        if self.has_moved {
            app.document.continue_edit();
        }
        let has_moved = change(app);
        self.has_moved = self.has_moved || has_moved;
        has_moved
    }

    pub(crate) fn put_down(&mut self) {
        *self = MoveMode::default();
    }
}

pub(crate) fn say_carried(app: &mut App, name: &str) {
    let row = named(messages::MSG_MOVING_ROW, &[(fill::NAME, name.into())]);
    let message = named(messages::MSG_MOVING, &[(fill::WHAT, row.as_str().into())]);
    app.say(&message);
}
