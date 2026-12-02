// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Move mode of a list (`UX.md`'s `LS2`): a row is picked up, the arrows carry it, and it is put down, all the
//! carries of one move making one undo step.

use llamatron_names::fill;
use llamatron_strings::{messages, named};

use crate::page_core::app::App;

/// Whether a list's row is picked up, and whether a carry has moved it yet.
#[derive(Clone, Copy, Default)]
pub(crate) struct MoveMode {
    carrying: bool,
    moved: bool,
}

impl MoveMode {
    pub(crate) fn is_carrying(&self) -> bool {
        self.carrying
    }

    /// Pick up a row, saying which by the name it shows.
    pub(crate) fn pick_up(&mut self, app: &mut App, name: &str) {
        self.carrying = true;
        self.moved = false;
        say_carried(app, name);
    }

    /// Carry the row with a change of the set, which says whether the row moved; whether it did. The first carry that
    /// moves the row starts the move's undo step, and each carry after it joins that step: a carry that moves nothing,
    /// as one against the list's end, starts none, so that the move never joins the edit before it.
    pub(crate) fn carry(&mut self, app: &mut App, change: impl FnOnce(&mut App) -> bool) -> bool {
        if self.moved {
            app.document.continue_edit();
        }
        let moved = change(app);
        self.moved = self.moved || moved;
        moved
    }

    /// Put the row down where it is.
    pub(crate) fn put_down(&mut self) {
        *self = MoveMode::default();
    }
}

/// Say which row Move mode carries, by the name it shows.
pub(crate) fn say_carried(app: &mut App, name: &str) {
    let row = named(messages::MSG_MOVING_ROW, &[(fill::NAME, name.into())]);
    let said = named(messages::MSG_MOVING, &[(fill::WHAT, row.as_str().into())]);
    app.say(&said);
}
