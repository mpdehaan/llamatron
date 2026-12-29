// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's view: a grid of hits, a row a voice, over the lanes of the voice a hit was last put on.

pub mod edits;
#[cfg(test)]
mod hit_steps_tests;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::kit_rows::{kit_rows, KitRow};
use llamatron_model::objects::song::DEFAULT_VELOCITY;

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
        let place = self.voice_place(rows.len());
        rows.swap_remove(place)
    }

    /// The place of the voice under the cursor among the kit's.
    pub fn kit_voice_place(&self) -> usize {
        self.voice_place(self.voice_count())
    }

    /// The voice under the cursor by its place from 0 among a count of voices, the last where the cursor is past it.
    fn voice_place(&self, count: usize) -> usize {
        self.view.kit().voice().min(count.saturating_sub(1))
    }

    /// The hit of the voice and the step under the cursor.
    pub fn hit(&self) -> Option<KitHit> {
        self.kit_place().hit(self.document.setlist())
    }

    /// The velocity H plays the cursor's voice at: its hit's own; the song's Default velocity, for a hit at it; the
    /// velocity last stepped to, where no hit is.
    pub fn heard_velocity(&self) -> i64 {
        let default = self.document.song().get(&DEFAULT_VELOCITY);
        self.hit().map_or(self.view.velocity(), |hit| hit.velocity.or_default(default))
    }
}
