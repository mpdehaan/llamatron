// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Giving clips of a song patterns of their own: every clip outside them keeps the pattern it plays, the first of them to
//! play a pattern no clip outside plays keeps it, and every other plays a copy, named as a duplicate is. The set makes
//! the copies once every clip has its names.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;

use crate::commands::operation::Target;
use crate::objects::clip::{ClipSlot, PATTERNS};
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::naming::copy_name;
use crate::objects::song::clipboard::ArrangePlace;

/// The clips given patterns of their own: every clip of the song, or those at a place of Arrange (a cell's clip, a
/// scene's clips or a track's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FracturedClips {
    Song,
    At(ArrangePlace),
}

impl FracturedClips {
    /// The clips an operation's target points at: the song's, or those at the place of Arrange it is; none for any
    /// other target.
    pub fn of(target: &Target) -> Option<FracturedClips> {
        match target {
            Target::Song => Some(FracturedClips::Song),
            Target::Arranged { place, .. } => Some(FracturedClips::At(*place)),
            _ => None,
        }
    }

    /// Whether the clips are one cell's alone.
    pub fn is_one_clip(self) -> bool {
        matches!(self, FracturedClips::At(ArrangePlace::Cell { .. }))
    }

    /// Whether the clip of a cell, by its scene and its track, is among the clips.
    pub(crate) fn holds(self, scene: SceneId, track: TrackId) -> bool {
        match self {
            FracturedClips::Song => true,
            FracturedClips::At(ArrangePlace::Scene(id)) => id == scene,
            FracturedClips::At(ArrangePlace::Track(id)) => id == track,
            FracturedClips::At(ArrangePlace::Cell { scene: at, track: on }) => {
                at == scene && on == track
            }
        }
    }
}

/// The names taken so far, the patterns a clip has played, and the copies to make, each the pattern copied and the
/// copy's name.
pub(crate) struct PatternCopies {
    taken: Vec<String>,
    seen: Vec<String>,
    copies: Vec<(String, String)>,
}

impl PatternCopies {
    /// Starts with the names of the set's patterns taken.
    pub(crate) fn of(taken: Vec<String>) -> PatternCopies {
        PatternCopies { taken, seen: Vec::new(), copies: Vec::new() }
    }

    /// Marks the patterns a clip that keeps its own plays as played, so that every clip given patterns of its own plays
    /// copies of them.
    pub(crate) fn keep_patterns(&mut self, clip: &ClipSlot) {
        self.seen.extend(clip.get(&PATTERNS));
    }

    /// Gives a clip patterns of its own: each it names that an earlier clip played becomes a copy, a pattern named twice
    /// in its own list staying one.
    pub(crate) fn give_own_patterns(&mut self, clip: &mut ClipSlot) -> Result<(), ValueError> {
        let mut own: Vec<(String, String)> = Vec::new();
        for name in clip.get(&PATTERNS) {
            if own.iter().any(|(old, _)| *old == name) {
                continue;
            }
            let new = self.own_name(&name);
            own.push((name, new));
        }
        self.seen.extend(own.iter().map(|(_, new)| new.clone()));
        let renamed = |name: &str| {
            own.iter().find(|(old, _)| old == name).map_or(name.to_string(), |(_, new)| new.clone())
        };
        clip.play_renamed_patterns(&renamed)
    }

    /// The copies to make, each the pattern copied and the copy's name, in the order the clips asked for them.
    pub(crate) fn copies(self) -> Vec<(String, String)> {
        self.copies
    }

    /// The pattern a clip plays for one it names: the pattern itself the first time it is played, else a new copy.
    fn own_name(&mut self, name: &str) -> String {
        if !self.seen.iter().any(|each| each == name) {
            return name.to_string();
        }
        let new = copy_name(name, &self.taken);
        self.taken.push(new.clone());
        self.copies.push((name.to_string(), new.clone()));
        new
    }
}
