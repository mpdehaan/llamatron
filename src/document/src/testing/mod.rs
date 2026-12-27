// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the tests read of an open set (1599 A) or of any history, how many steps there are to undo; and the
//! sets, names and finders the tests of every crate above the document share.

pub mod fixtures;
pub mod found;
pub mod sets;
pub mod test_names;

use super::Document;
use crate::history::History;

impl Document {
    /// The steps there are to undo, the one the gesture going on makes as it ends included.
    pub fn undo_step_count(&self) -> u64 {
        let is_changing =
            self.history.is_in_gesture() && self.setlist != self.history.current().set;
        self.history.step_count() + u64::from(is_changing)
    }
}

impl<T> History<T> {
    /// The steps there are to undo, the one the gesture going on makes as it ends included.
    pub fn step_count(&self) -> u64 {
        self.undo.len() as u64 + u64::from(self.has_changed_in_gesture())
    }
}
