// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which track a scene's clips grab their notes from, and the circle a grab would close.

use llamatron_core::editing::described::HasSettings as _;

use super::Song;
use crate::objects::clip;

impl Song {
    fn grabbed_track(&self, index: usize, track: &str) -> Option<String> {
        let scene = self.scenes().get(index)?;
        scene.clip_slot(track)?.own(&clip::GRAB_TRACK)
    }

    /// The circle of grabs a clip of a scene would close by grabbing another track's notes, from its track round to it
    /// again; None where the grab closes none.
    pub fn grab_circle(&self, index: usize, track: &str, other: &str) -> Option<Vec<String>> {
        let mut circle = vec![track.to_string(), other.to_string()];
        let mut current = other.to_string();
        loop {
            let next = self.grabbed_track(index, &current)?;
            if next == track {
                circle.push(track.to_string());
                return Some(circle);
            }
            if circle.contains(&next) {
                return None;
            }
            circle.push(next.clone());
            current = next;
        }
    }
}
