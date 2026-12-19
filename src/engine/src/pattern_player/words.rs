// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which of its pattern's Words each note of a pass says: the lines in order, looping, one to each note or chord the
//! pass strikes, so that notes starting together share a line, the count starting again with each pass; each marked
//! by its place among every line a speech synth's sound holds (`Setlist::words_lines`).

use crate::sound::{visit_played_mut, Playable};

/// A pattern's lines among every line a sound holds: where the first stands, and how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct WordsLines {
    pub(super) first: usize,
    pub(super) count: usize,
}

/// Mark each note of a pass's sounds with the line of Words it says; a pattern with no lines marks none.
pub(super) fn mark_words_lines(sounds: &mut [Playable], lines: WordsLines) {
    if lines.count == 0 {
        return;
    }
    let mut struck = 0;
    visit_played_mut(sounds, &mut |sound| {
        // A line past the largest a mark holds is left unmarked, so that it says nothing rather than another line.
        let line = u16::try_from(lines.first + struck % lines.count).ok();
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
