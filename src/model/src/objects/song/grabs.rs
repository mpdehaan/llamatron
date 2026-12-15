// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which track a scene's clips grab their notes from, and the circle a grab would close.

use llamatron_core::editing::described::HasSettings as _;

use super::Song;
use crate::objects::clip;
use crate::objects::ids::TrackId;

impl Song {
    fn grabbed_track(&self, index: usize, track: TrackId) -> Option<TrackId> {
        let scene = self.scenes().get(index)?;
        scene.clip_slot(track)?.own(&clip::GRAB_TRACK)
    }

    /// The circle of grabs a clip of a scene would close by grabbing another track's notes, from its track round to it
    /// again; None where the grab closes none.
    pub fn grab_circle(
        &self,
        index: usize,
        track: TrackId,
        other: TrackId,
    ) -> Option<Vec<TrackId>> {
        let mut circle = vec![track, other];
        let mut current = other;
        loop {
            let next = self.grabbed_track(index, current)?;
            if next == track {
                circle.push(track);
                return Some(circle);
            }
            if circle.contains(&next) {
                return None;
            }
            circle.push(next);
            current = next;
        }
    }
}
