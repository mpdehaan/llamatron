// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a kit's grid's cursor is, for every front end, as the model's hit edits take it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::pattern::hit_edits::KitPlace;
use llamatron_model::objects::song::DEFAULT_VELOCITY;

use crate::pattern_page::PatternPage;

impl PatternPage<'_> {
    /// The hit under the cursor as the model's hit edits take it: the voice's sound and the cursor's step, the lane `[`
    /// and `]` step there, and the velocity a new hit has.
    pub fn kit_place(&self) -> KitPlace {
        KitPlace {
            name: self.name.to_string(),
            sound: self.kit_row().sound,
            step: self.cursor_step(),
            lane: self.view.kit().stepped_lane(),
            velocity: self.document.song().get(&DEFAULT_VELOCITY),
        }
    }
}
