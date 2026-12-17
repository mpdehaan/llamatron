// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a kit's grid's cursor is, for every front end, as the model's hit edits take it, and the track whose
//! instrument plays the pattern.

use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::{
    listened_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::pattern::hit_edits::KitPlace;

use crate::pattern_page::PatternPage;

impl PatternPage<'_> {
    /// The hit under the cursor as the model's hit edits take it: the voice's sound and the cursor's step, the lane `[`
    /// and `]` step there, and the velocity a hit put there starts at.
    pub fn kit_place(&self) -> KitPlace {
        KitPlace {
            name: self.name.to_string(),
            sound: self.kit_row().sound,
            step: self.cursor_step(),
            lane: self.view.kit().stepped_lane(),
            velocity: self.view.velocity(),
        }
    }

    /// The track whose instrument plays the pattern, where the current song has one: the track whose clip opened its
    /// page, where one did, as the text UI found it.
    pub fn kit_track(&self) -> Option<TrackId> {
        let ListenInstrument::Held(key) =
            listened_instrument(self.document.scope(), self.name, self.opened_track)
        else {
            return None;
        };
        InstrumentOwner::of_key(&key).map(|held| held.track)
    }
}
