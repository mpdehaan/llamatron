// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord window's lists, in their order from the left, each with its heading and the choice each of its rows is.

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_strings::labels;

use crate::file::constants::file_format::{CHORD_SYMBOLS, TENSIONS};
use crate::fundamentals::scale_types::SCALE_CATEGORIES;
use crate::objects::choices::note_doubling::NoteDoubling;
use crate::objects::pattern::rows::INVERSIONS;

/// The Chord window's lists, in their order from the left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChordList {
    #[default]
    Quality,
    Inversion,
    Double,
    Tension,
    Scale,
}

/// The row of a list that chooses nothing: a single note, no inversion, no doubling, and no scale borrowed.
pub const NOTHING_ROW: usize = 0;

impl ChordList {
    pub const ALL: [ChordList; 5] = [
        ChordList::Quality,
        ChordList::Inversion,
        ChordList::Double,
        ChordList::Tension,
        ChordList::Scale,
    ];

    /// The list's place from the left among every list.
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn heading(self) -> &'static str {
        match self {
            ChordList::Quality => labels::ColumnHeadings::SELECT_QUALITY,
            ChordList::Inversion => labels::ColumnHeadings::INVERSION,
            ChordList::Double => labels::ColumnHeadings::DOUBLE,
            ChordList::Tension => labels::ColumnHeadings::TENSIONS,
            ChordList::Scale => labels::ColumnHeadings::BORROW_SCALE,
        }
    }

    pub fn row_count(self) -> usize {
        match self {
            ChordList::Quality => CHORD_SYMBOLS.len() + 1,
            ChordList::Inversion => INVERSIONS.len() + 1,
            ChordList::Double => NoteDoubling::WORDS.len() + 1,
            ChordList::Tension => TENSIONS.len(),
            ChordList::Scale => SCALE_CATEGORIES.len() + 1,
        }
    }
}

/// What the row of a list whose first row chooses nothing chooses, of some choices.
fn chosen_on<T>(choices: &[T], row: usize) -> Option<&T> {
    choices.get(row.checked_sub(1)?)
}

/// The row of a list whose first row chooses nothing that chooses a choice, of some choices.
fn row_of<T: PartialEq>(choices: &[T], chosen: Option<&T>) -> usize {
    let place = chosen.and_then(|chosen| choices.iter().position(|choice| choice == chosen));
    place.map_or(NOTHING_ROW, |place| place + 1)
}

/// The chord symbol that a row of the Quality list chooses; none on the row of a single note.
pub fn quality_on(row: usize) -> Option<&'static str> {
    chosen_on(CHORD_SYMBOLS, row).copied()
}

pub fn row_of_quality(symbol: Option<&str>) -> usize {
    row_of(CHORD_SYMBOLS, symbol.as_ref())
}

pub fn inversion_on(row: usize) -> Option<i64> {
    chosen_on(INVERSIONS, row).copied()
}

pub fn row_of_inversion(inversion: Option<i64>) -> usize {
    row_of(INVERSIONS, inversion.as_ref())
}

/// The doubling that a row of the Double list chooses, by its word.
pub fn doubling_on(row: usize) -> Option<&'static str> {
    chosen_on(NoteDoubling::WORDS, row).copied()
}

pub fn row_of_doubling(doubling: Option<&str>) -> usize {
    row_of(NoteDoubling::WORDS, doubling.as_ref())
}

/// The row of the Borrow scale list of a scale type's category; the row that borrows none for no type, or a type of no
/// category.
pub fn row_of_scale_type(kind: Option<&str>) -> usize {
    let has_kind = |(_, kinds): &(&str, &[&str])| kind.is_some_and(|kind| kinds.contains(&kind));
    SCALE_CATEGORIES.iter().position(has_kind).map_or(NOTHING_ROW, |place| place + 1)
}

/// A category of scale types on a row of the Borrow scale list: its name and its scale types; none on the row that
/// borrows none.
pub fn scale_category(row: usize) -> Option<(&'static str, &'static [&'static str])> {
    chosen_on(SCALE_CATEGORIES, row).copied()
}
