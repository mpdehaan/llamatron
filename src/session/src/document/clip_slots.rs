// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts a pattern dragged onto one of Arrange's cells: a clip goes only onto a track of its patterns' kind.

use llamatron_core::editing::refused::Refused;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::song::clip_patterns::{put_clip, write_clip_patterns};
use llamatron_strings::messages;

use crate::document::Document;

/// A cell of Arrange: a scene, by its place, and a track, by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrangeCell {
    pub scene: usize,
    pub track: TrackId,
}

impl Document {
    /// Puts a pattern dragged onto a cell: a clip playing it where the cell is empty, else the cell's clip plays it
    /// alone; refused onto a track of the other kind.
    pub fn drop_pattern(&mut self, cell: ArrangeCell, pattern: &str) -> Result<(), Refused> {
        let clip = ClipSlot::playing(pattern)?;
        if !self.song().suits_track(self.setlist(), &clip, cell.track) {
            return Err(Refused::said(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND.to_string()));
        }
        let ArrangeCell { scene, track } = cell;
        let is_empty =
            self.song().scenes().get(scene).and_then(|each| each.clip_slot(track)).is_none();
        self.change_set_in(|scope| {
            if is_empty {
                put_clip(scope, scene, track, clip)
            } else {
                write_clip_patterns(scope, scene, track, vec![pattern.to_string()])
            }
        })
    }
}
