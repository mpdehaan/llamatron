// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Giving every clip of a song patterns of its own: the first clip to play a pattern keeps it, and every later clip that
//! plays it plays a copy, named as a duplicate is. The set makes the copies once every clip has its names.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;

use crate::objects::clip::{ClipSlot, PATTERNS};
use crate::objects::naming::copy_name;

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
