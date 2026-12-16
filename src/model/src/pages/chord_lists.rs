// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog's lists, in their order from the left, each with its heading, and the Borrow scale list's rows: the
//! row that borrows no scale, then a row for each category of scale types.

use llamatron_strings::labels;

use crate::fundamentals::scale_types::SCALE_CATEGORIES;

/// The Chord dialog's lists, in their order from the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordList {
    Quality,
    Inversion,
    Double,
    Tension,
    Scale,
}

/// The Borrow scale list's row that borrows no scale.
pub const NOT_BORROWED_ROW: usize = 0;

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

    /// The heading over the list.
    pub fn heading(self) -> &'static str {
        match self {
            ChordList::Quality => labels::ColumnHeadings::SELECT_QUALITY,
            ChordList::Inversion => labels::ColumnHeadings::INVERSION,
            ChordList::Double => labels::ColumnHeadings::DOUBLE,
            ChordList::Tension => labels::ColumnHeadings::TENSIONS,
            ChordList::Scale => labels::ColumnHeadings::BORROW_SCALE,
        }
    }
}

/// The Borrow scale row of a scale type's category; the row that borrows none for no type, or a type of no category.
pub fn row_of_scale_type(kind: Option<&str>) -> usize {
    let Some(kind) = kind else {
        return NOT_BORROWED_ROW;
    };
    SCALE_CATEGORIES
        .iter()
        .position(|(_, kinds)| kinds.contains(&kind))
        .map_or(NOT_BORROWED_ROW, |row| row + 1)
}

/// A Borrow scale row's category: its name and its scale types.
pub fn scale_category(row: usize) -> (&'static str, &'static [&'static str]) {
    SCALE_CATEGORIES[row - 1]
}

/// How many rows the Borrow scale list has: the row that borrows none and a row a category.
pub fn scale_row_count() -> usize {
    SCALE_CATEGORIES.len() + 1
}
