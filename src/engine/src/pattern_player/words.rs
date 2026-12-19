// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which of its pattern's Words each note of a pass says: the lines in order, looping, one to each note or chord the
//! pass strikes, so that notes starting together share a line, the count starting again with each pass.

use crate::sound::{visit_played_mut, Playable};

/// Mark each note of a pass's sounds with the line of Words it says, out of a number of lines; a pattern with no lines
/// marks none.
pub(super) fn mark_words_lines(sounds: &mut [Playable], line_count: usize) {
    if line_count == 0 {
        return;
    }
    let mut struck = 0;
    visit_played_mut(sounds, &mut |sound| {
        // A line past the largest a mark holds is left unmarked, so that it says nothing rather than another line.
        let line = u16::try_from(struck % line_count).ok();
        let notes = match sound {
            Playable::Note(note) => std::slice::from_mut(note),
            Playable::Chord { notes, .. } => notes.as_mut_slice(),
            Playable::Rest(_) | Playable::Held { .. } | Playable::Phrase { .. } => return,
        };
        for note in notes {
            note.words_line = line;
        }
        struck += 1;
    });
}
