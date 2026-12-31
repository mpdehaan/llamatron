// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords named over a whole pattern: those that are written in it and those that sound under it.

use crate::objects::pattern::chord_spans::SoundingChord;
use crate::objects::pattern::notes::{note_steps, starts_chord};
use crate::objects::pattern::roll::Roll;
use crate::objects::pattern::roll_notes::RollNote;

impl Roll<'_> {
    /// The pattern's own chords, then those under it: of two on one step, the first is the one to name.
    pub fn chords_with_own(&self) -> Vec<SoundingChord> {
        let own = note_steps(self.pattern).into_iter().filter_map(|start| self.own_chord(start));
        own.chain(self.chords().iter().cloned()).collect()
    }

    /// The chord that starts on a step of the pattern; none where no chord does, where its notes have no name together,
    /// or where the rows are degrees of no scale.
    fn own_chord(&self, start: usize) -> Option<SoundingChord> {
        if !starts_chord(self.pattern, start) {
            return None;
        }
        let root = self.sounding_key(self.pitch_of(start)?)?;
        let sounds_root = !self.is_root_moved_or_omitted(start);
        let others = self.ghost_pitches(start).into_iter().filter_map(|row| self.sounding_key(row));
        let struck: Vec<i64> = sounds_root.then_some(root).into_iter().chain(others).collect();
        let last = self.notes().filter(|note| note.first_step() == start).map(RollNote::last_step);
        SoundingChord::new(start..last.max()? + 1, root, &struck)
    }
}
