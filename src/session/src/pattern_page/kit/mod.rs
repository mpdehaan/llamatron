// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's view: a grid of hits, a row a voice, over the lanes of the voice a hit was last put on.

pub mod edits;
#[cfg(test)]
mod hit_steps_tests;

use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::kit_rows::{kit_rows, KitRow};

use crate::pattern_page::PatternPage;

impl PatternPage<'_> {
    pub fn kit_rows(&self) -> Vec<KitRow> {
        kit_rows(self.document.scope(), self.name, None)
    }

    pub fn voice_count(&self) -> usize {
        self.kit_rows().len()
    }

    /// The voice under the cursor.
    pub fn kit_row(&self) -> KitRow {
        let mut rows = self.kit_rows();
        let last = rows.len().saturating_sub(1);
        rows.swap_remove(self.view.kit().voice().min(last))
    }

    /// The hit of the voice and the step under the cursor.
    pub fn hit(&self) -> Option<KitHit> {
        self.kit_place().hit(self.document.setlist())
    }

    /// The velocity H plays the cursor's voice at: its hit's, or a new hit's where the step has none.
    pub fn heard_velocity(&self) -> i64 {
        self.hit().map_or(self.kit_place().velocity, |hit| hit.velocity)
    }
}
