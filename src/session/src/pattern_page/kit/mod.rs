// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's view: a grid of hits, a row a voice, over the lanes of the voice a hit was last put on.

pub mod edits;
#[cfg(test)]
mod hit_steps_tests;

use llamatron_model::objects::pattern::kit_grid::KitGrid;
use llamatron_model::objects::pattern::kit_hits::KitHit;

use crate::pattern_page::PatternPage;

impl<'a> PatternPage<'a> {
    pub fn kit_grid(&self) -> KitGrid<'a> {
        KitGrid::of(self.document.scope(), self.name, self.view.fixed_rows())
    }

    /// The sound of the voice under the cursor.
    pub fn voice_sound(&self) -> i64 {
        self.kit_grid().drum(self.view.kit().voice() as i64).sound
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
