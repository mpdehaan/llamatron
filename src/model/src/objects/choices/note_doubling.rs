// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which notes of a chord a step plays again an octave away.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{labels, messages};

use crate::file::constants::file_format::DoublingWords;
use crate::fundamentals::doubled_notes::{doubled_notes, DoubleChoice};

/// Which notes of a chord a step plays again an octave away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteDoubling {
    LowUp,
    AllUp,
    AllDown,
    TopDown,
}

impl ClosedSet for NoteDoubling {
    const ALL: &'static [NoteDoubling] =
        &[NoteDoubling::LowUp, NoteDoubling::AllUp, NoteDoubling::AllDown, NoteDoubling::TopDown];
    const WORDS: &'static [&'static str] = &[
        DoublingWords::LOW_UP,
        DoublingWords::ALL_UP,
        DoublingWords::ALL_DOWN,
        DoublingWords::TOP_DOWN,
    ];
}

impl NoteDoubling {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        match self {
            NoteDoubling::LowUp => labels::MSG_LOW_UP_DOUBLING,
            NoteDoubling::AllUp => labels::MSG_ALL_UP_DOUBLING,
            NoteDoubling::AllDown => labels::MSG_ALL_DOWN_DOUBLING,
            NoteDoubling::TopDown => labels::MSG_TOP_DOWN_DOUBLING,
        }
    }

    /// The notes of a chord, lowest first, that the doubling plays again: from its first place to its last, each counted
    /// from the bottom, or from the top when negative, held to the chord.
    pub fn doubled<T>(self, lowest_first: &[T]) -> &[T] {
        let DoubleChoice { first, last, .. } = self.choice();
        let count = lowest_first.len() as i64;
        let at = |place: i64| {
            (if place < 0 { (count + place).max(0) } else { place.min(count) }) as usize
        };
        let (from, to) = (at(first), last.map_or(lowest_first.len(), at));
        &lowest_first[from..to.max(from)]
    }

    /// How many octaves the doubled notes are moved, up or down.
    pub fn octaves(self) -> i64 {
        self.choice().octaves
    }

    #[expect(
        clippy::expect_used,
        reason = "the table of doubled notes has a row for every doubling"
    )]
    fn choice(self) -> DoubleChoice {
        *doubled_notes(self.word()).expect("every doubling is in the table")
    }

    /// What the doubling plays, as a sentence about the chord says it.
    pub fn said(self) -> &'static str {
        match self {
            NoteDoubling::LowUp => messages::MSG_LOW_UP_DOUBLING_SAID,
            NoteDoubling::AllUp => messages::MSG_ALL_UP_DOUBLING_SAID,
            NoteDoubling::AllDown => messages::MSG_ALL_DOWN_DOUBLING_SAID,
            NoteDoubling::TopDown => messages::MSG_TOP_DOWN_DOUBLING_SAID,
        }
    }
}
