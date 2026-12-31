// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a pattern's drawing scrolls so that its cursor is in sight: the steps across, and the rows of its grid down.

use std::ops::Range;

use crate::viewport::ScrollingList;

/// Where the highest row on screen of a pattern's grid is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TopRow {
    /// Where the grid opens: its lowest row on screen the one it opens on, where it names one, else its cursor's row
    /// centered.
    #[default]
    Opening,
    /// Where the cursor's row is centered.
    Centered,
    At(i64),
}

impl TopRow {
    /// The top once the rows on screen climb by a number of rows, or go down by one below zero; the same until the grid
    /// was first laid out.
    pub fn moved_by(self, rows: i64) -> TopRow {
        match self {
            TopRow::At(top) => TopRow::At(top + rows),
            TopRow::Opening | TopRow::Centered => self,
        }
    }
}

/// A grid's rows by their numbers, highest first, the one that stays in sight, the lines there are for them, and the
/// lowest row on screen when the grid opens, where it opens on one.
pub struct RowSpan<'a> {
    pub rows: &'a [i64],
    pub cursor: i64,
    pub room: usize,
    pub opening: Option<i64>,
}

impl RowSpan<'_> {
    /// The rows on screen, by their places from the highest, once the grid scrolls only as far as shows its cursor's
    /// row, from where it was before.
    pub fn on_screen(&self, top: TopRow) -> Range<usize> {
        let RowSpan { rows, cursor, room, opening } = *self;
        // A row there was may be gone, such as that of a sharp whose last note went.
        let first_at_or_below = |number: i64| rows.iter().position(|row| *row <= number);
        let cursor = first_at_or_below(cursor).unwrap_or(0);
        let centered = cursor.saturating_sub(room / 2);
        let previous_first = match (top, opening) {
            (TopRow::At(top), _) => first_at_or_below(top).unwrap_or(cursor),
            (TopRow::Opening, Some(lowest)) => {
                first_at_or_below(lowest).map_or(centered, |last| (last + 1).saturating_sub(room))
            }
            (TopRow::Opening | TopRow::Centered, _) => centered,
        };
        ScrollingList { item_count: rows.len(), visible_count: room, previous_first, cursor }
            .visible_items()
    }

    pub fn top(&self, top: TopRow) -> i64 {
        self.rows[self.on_screen(top).start]
    }
}

/// The steps on screen of a count with room for a number of them, scrolled from the first shown before only as far as
/// shows the cursor's step.
pub fn steps_window(
    count: usize,
    shown: usize,
    previous_first: usize,
    cursor: usize,
) -> Range<usize> {
    ScrollingList { item_count: count, visible_count: shown, previous_first, cursor }
        .visible_items()
}
