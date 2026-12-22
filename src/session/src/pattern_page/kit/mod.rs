// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's view: a grid of hits, a row a voice, over the lanes of the voice a hit was last put on.

pub mod edits;

use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::kit_rows::{kit_rows, KitRow};
use llamatron_model::pages::instrument_choices::FIRST_VOICE;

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

    /// The voice under the cursor by its number, as a kit's Instrument page numbers its voices.
    pub fn kit_voice_number(&self) -> usize {
        self.voice_place(self.voice_count()) + FIRST_VOICE
    }

    /// The voice under the cursor by its place from 0 among a count of voices, the last where the cursor is past it.
    fn voice_place(&self, count: usize) -> usize {
        self.view.kit().voice().min(count.saturating_sub(1))
    }

    /// The hit of the voice and the step under the cursor.
    pub fn hit(&self) -> Option<KitHit> {
        let pattern = self.document.setlist().pattern(self.name)?;
        let sound = self.kit_row().sound;
        pattern.hits().at(sound, self.cursor_step())
    }

    /// The velocity H plays the cursor's voice at: its hit's own; the Default velocity of the track that plays the
    /// pattern, for a hit at the Default velocity (2569 A); the velocity last stepped to, where no hit is.
    pub fn heard_velocity(&self) -> i64 {
        let stepped = self.view.velocity();
        self.hit().map_or(stepped, |hit| {
            hit.velocity.or_default(self.document.song().default_velocity_of(self.kit_track()))
        })
    }
}
