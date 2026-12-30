// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which notes of a chord a step plays again an octave away.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{labels, messages};

use crate::file::constants::file_format::DoublingWords;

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
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// What a doubling is: the name a page shows it by; what it plays, as a sentence about the chord says it; and which
/// notes of a chord, lowest first, it plays again, from its first place to its last (None for the end), each counted
/// from the bottom, or from the top when negative, moved by so many octaves, up or down.
struct DoublingTraits {
    shown_name: &'static str,
    said: &'static str,
    first: i64,
    last: Option<i64>,
    octaves: i64,
}

/// The places a doubling counts from: the lowest note, the note above it, and the highest note.
const LOWEST: i64 = 0;
const SECOND_LOWEST: i64 = 1;
const HIGHEST: i64 = -1;
/// The octave a doubling moves its notes by, up or down.
const OCTAVE_UP: i64 = 1;
const OCTAVE_DOWN: i64 = -1;

impl NoteDoubling {
    fn traits(self) -> DoublingTraits {
        let (shown_name, said, first, last, octaves) = match self {
            NoteDoubling::LowUp => (
                labels::MSG_LOW_UP_DOUBLING,
                messages::MSG_LOW_UP_DOUBLING_SAID,
                LOWEST,
                Some(SECOND_LOWEST),
                OCTAVE_UP,
            ),
            NoteDoubling::AllUp => (
                labels::MSG_ALL_UP_DOUBLING,
                messages::MSG_ALL_UP_DOUBLING_SAID,
                LOWEST,
                None,
                OCTAVE_UP,
            ),
            NoteDoubling::AllDown => (
                labels::MSG_ALL_DOWN_DOUBLING,
                messages::MSG_ALL_DOWN_DOUBLING_SAID,
                LOWEST,
                None,
                OCTAVE_DOWN,
            ),
            NoteDoubling::TopDown => (
                labels::MSG_TOP_DOWN_DOUBLING,
                messages::MSG_TOP_DOWN_DOUBLING_SAID,
                HIGHEST,
                None,
                OCTAVE_DOWN,
            ),
        };
        DoublingTraits { shown_name, said, first, last, octaves }
    }

    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        self.traits().shown_name
    }

    /// What the doubling plays, as a sentence about the chord says it.
    pub fn said(self) -> &'static str {
        self.traits().said
    }

    /// The notes of a chord, lowest first, that the doubling plays again, never more than the chord has.
    pub fn doubled<T>(self, lowest_first: &[T]) -> &[T] {
        let DoublingTraits { first, last, .. } = self.traits();
        let count = lowest_first.len() as i64;
        let at = |place: i64| {
            (if place < 0 { (count + place).max(0) } else { place.min(count) }) as usize
        };
        let (from, to) = (at(first), last.map_or(lowest_first.len(), at));
        &lowest_first[from..to.max(from)]
    }

    /// Whether the doubling plays every note of the chord again, rather than one.
    pub fn is_whole_chord(self) -> bool {
        let DoublingTraits { first, last, .. } = self.traits();
        first == LOWEST && last.is_none()
    }

    /// How many octaves the doubled notes are moved, up or down.
    pub fn octaves(self) -> i64 {
        self.traits().octaves
    }
}
