// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a pattern's drawing scrolls to keep its cursor in sight: the steps across, and the piano roll's pitches down.

use std::ops::Range;

use crate::pattern_grid::CELL_WIDTH;
use crate::viewport::ScrollingList;
use crate::LABEL_GAP;

/// The piano roll's pitch rows, the one with the cursor, and the lines there are for them.
pub struct PitchSpan<'a> {
    pub rows: &'a [i64],
    pub pitch: i64,
    pub room: usize,
}

/// How many steps fit across a width beside labels of a width.
pub fn visible_step_count(width: usize, label_width: usize) -> usize {
    (width.saturating_sub(label_width + LABEL_GAP) / (CELL_WIDTH + 1)).max(1)
}

/// The steps on screen of a count with room for a number of them, scrolled from the first shown before only as far as
/// keeps the cursor's step in sight.
pub fn steps_window(
    count: usize,
    shown: usize,
    previous_first: usize,
    cursor: usize,
) -> Range<usize> {
    ScrollingList { item_count: count, visible_count: shown, previous_first, cursor }
        .visible_items()
}

/// The highest pitch on screen once the roll scrolls to keep its cursor's row in sight, from the highest shown before
/// (none centers the cursor's row), a line a row.
pub fn scroll_top_pitch(top_pitch: Option<i64>, span: &PitchSpan<'_>) -> i64 {
    let PitchSpan { rows, pitch, room } = *span;
    let cursor = rows.iter().position(|row| *row == pitch).unwrap_or(0);
    let top_pitch = top_pitch.unwrap_or_else(|| rows[cursor.saturating_sub(room / 2)]);
    let previous_first = rows.iter().position(|row| *row <= top_pitch).unwrap_or(cursor);
    let list =
        ScrollingList { item_count: rows.len(), visible_count: room, previous_first, cursor };
    rows[list.visible_items().start]
}

/// The pitch rows on screen from the highest shown (none from the highest row), as many as fit the room, a line a
/// row.
pub fn visible_pitches(top_pitch: Option<i64>, span: &PitchSpan<'_>) -> Vec<i64> {
    let PitchSpan { rows, room, .. } = *span;
    let top_pitch = top_pitch.unwrap_or(rows[0]);
    let top = rows.iter().position(|row| *row <= top_pitch).unwrap_or(0);
    rows[top..(top + room).min(rows.len())].to_vec()
}
