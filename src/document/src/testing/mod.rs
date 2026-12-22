// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the tests read of an open set (1599 A) or of any history, how many undo steps its edits have made; and the
//! sets, names and finders the tests of every crate above the document share.

pub mod fixtures;
pub mod found;
pub mod sets;
pub mod test_names;

use super::Document;
use crate::history::History;

impl Document {
    pub fn undo_step_count(&self) -> u64 {
        self.history.step_count()
    }
}

impl<T> History<T> {
    pub fn step_count(&self) -> u64 {
        self.steps_made
    }
}
