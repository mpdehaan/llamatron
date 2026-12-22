// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ends each note where its pitch starts again, for the player's notes and the piano roll's alike.

use std::collections::HashMap;

use llamatron_math::Rational;

/// A note as far as its end follows from the notes after it: its pitch, where it starts, and where it ends.
pub trait EndedNote {
    fn pitch(&self) -> i64;
    fn start(&self) -> Rational;
    fn end_mut(&mut self) -> &mut Rational;
}

/// Notes in the order they start, each ended no later than the next start of its pitch, since a note's end is sent by its
/// pitch and would silence the later one.
pub fn end_at_next_starts<N: EndedNote>(notes: &mut [N]) {
    let mut next_starts: HashMap<i64, Rational> = HashMap::new();
    for note in notes.iter_mut().rev() {
        if let Some(next_start) = next_starts.insert(note.pitch(), note.start()) {
            let end = note.end_mut();
            *end = (*end).min(next_start);
        }
    }
}
