// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a pattern's drawing scrolls to keep its cursor in sight: the steps across, and the piano roll's pitches down.

use std::ops::Range;

use crate::viewport::ScrollingList;

/// Where the piano roll's highest row on screen stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RollTop {
    /// Where the roll opens: its lowest row on screen the lowest of the octave a drum is played in, else its cursor's
    /// row centered.
    #[default]
    Opening,
    /// Where the cursor's row is centered.
    Centered,
    /// On a pitch.
    Pitch(i64),
}

impl RollTop {
    /// The top once the rows on screen climb by a number of pitches, or go down by one below zero; the same until the
    /// roll was first laid out.
    pub fn moved_by(self, pitches: i64) -> RollTop {
        match self {
            RollTop::Pitch(top) => RollTop::Pitch(top + pitches),
            RollTop::Opening | RollTop::Centered => self,
        }
    }
}

/// The piano roll's pitch rows, the one with the cursor, the lines there are for them, and the lowest row on screen
/// when the roll opens, where it opens on an octave.
pub struct PitchSpan<'a> {
    pub rows: &'a [i64],
    pub pitch: i64,
    pub room: usize,
    pub opening: Option<i64>,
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

/// The highest pitch on screen once the roll scrolls to keep its cursor's row in sight, from where it stood before, a
/// line a row.
pub fn scroll_top_pitch(top: RollTop, span: &PitchSpan<'_>) -> i64 {
    let PitchSpan { rows, pitch, room, opening } = *span;
    let cursor = rows.iter().position(|row| *row == pitch).unwrap_or(0);
    let first_at_or_below = |pitch: i64| rows.iter().position(|row| *row <= pitch);
    let centered = cursor.saturating_sub(room / 2);
    let previous_first = match (top, opening) {
        (RollTop::Pitch(top), _) => first_at_or_below(top).unwrap_or(cursor),
        (RollTop::Opening, Some(lowest)) => {
            first_at_or_below(lowest).map_or(centered, |last| (last + 1).saturating_sub(room))
        }
        (RollTop::Opening | RollTop::Centered, _) => centered,
    };
    let list =
        ScrollingList { item_count: rows.len(), visible_count: room, previous_first, cursor };
    rows[list.visible_items().start]
}

/// The pitch rows on screen, the cursor's in sight, as many as fit the room, a line a row.
pub fn visible_pitches(top: RollTop, span: &PitchSpan<'_>) -> Vec<i64> {
    let PitchSpan { rows, room, .. } = *span;
    let top_pitch = scroll_top_pitch(top, span);
    let top = rows.iter().position(|row| *row <= top_pitch).unwrap_or(0);
    rows[top..(top + room).min(rows.len())].to_vec()
}
