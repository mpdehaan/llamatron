// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where each of a pattern page's views has its cursor, and how each view scrolls to show it.

use llamatron_drawing::geometry::Size;
use llamatron_drawing::pattern_grid::CELL_WIDTH;
use llamatron_drawing::viewport::{ScrollingList, VariableSizeList};
use llamatron_drawing::LABEL_GAP;
use llamatron_model::objects::pattern::notes;
use llamatron_model::objects::pattern::roll::Roll;

use crate::pattern_page::constants::LINES_AROUND_ROWS;
use crate::pattern_page::rows::{RowName, RowsViewInputs};
use crate::pattern_page::{PatternPage, PatternShown, PatternView};

/// The steps view's cursor: the row it is on, the first row on screen under the pinned ones, and the rows of the Degree
/// gauge that fit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowsCursor {
    pub(super) row: usize,
    pub(super) first_row: usize,
    pub(super) gauge_rows: usize,
}

/// The piano roll's cursor: the pitch it is on, and the highest pitch on screen; none until the page first places them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RollCursor {
    pub(super) pitch: Option<i64>,
    top_pitch: Option<i64>,
}

/// The piano roll's pitch rows, the one with the cursor, and the lines there are for them.
pub struct PitchSpan<'a> {
    pub rows: &'a [i64],
    pub pitch: i64,
    pub room: usize,
}

impl RollCursor {
    fn scroll_top_pitch(&mut self, roll: &Roll<'_>, span: &PitchSpan<'_>) {
        let PitchSpan { rows, pitch, room } = *span;
        let cursor = rows.iter().position(|row| *row == pitch).unwrap_or(0);
        let top_pitch = self.top_pitch.unwrap_or_else(|| rows[cursor.saturating_sub(room / 2)]);
        let top = rows.iter().position(|row| *row <= top_pitch).unwrap_or(cursor);
        let window = VariableSizeList {
            item_count: rows.len(),
            visible_size: room,
            size_of: &|places| lines_for(roll, &rows[places]),
        };
        self.top_pitch = Some(rows[window.scroll_to_cursor(top, Some(cursor))]);
    }

    pub fn visible_pitches(&self, roll: &Roll<'_>, span: &PitchSpan<'_>) -> Vec<i64> {
        let PitchSpan { rows, room, .. } = *span;
        let top_pitch = self.top_pitch.unwrap_or(rows[0]);
        let top = rows.iter().position(|row| *row <= top_pitch).unwrap_or(0);
        let window = VariableSizeList {
            item_count: rows.len(),
            visible_size: room,
            size_of: &|places| lines_for(roll, &rows[places]),
        };
        rows[window.visible_items(top)].to_vec()
    }
}

fn lines_for(roll: &Roll<'_>, pitches: &[i64]) -> usize {
    let ruled = pitches[..pitches.len().saturating_sub(1)]
        .iter()
        .filter(|each| roll.starts_an_octave(**each))
        .count();
    pitches.len() + ruled
}

/// How many steps fit across a width beside labels of a width.
pub fn visible_step_count(width: usize, label_width: usize) -> usize {
    (width.saturating_sub(label_width + LABEL_GAP) / (CELL_WIDTH + 1)).max(1)
}

impl PatternView {
    pub fn cursor_pitch(&self, roll: &Roll<'_>, rows: &[i64]) -> i64 {
        let pitch = match self.roll.pitch {
            Some(pitch) => pitch,
            None => notes::note_steps(roll.pattern)
                .first()
                .and_then(|step| roll.pitch_of(*step))
                .unwrap_or(roll.default_octave * roll.per_octave),
        };
        roll.snap_to_row(roll.clamp_pitch(pitch), rows)
    }

    pub fn row_cursor(&self, rows: &RowsViewInputs<'_>) -> (usize, RowName) {
        let reachable_rows = rows.reachable_rows();
        let place = self.rows.row.min(reachable_rows.len() - 1);
        (place, reachable_rows[place].clone())
    }

    fn steps_window(&self, count: usize, shown: usize) -> ScrollingList {
        ScrollingList {
            item_count: count,
            visible_count: shown,
            previous_first: self.first_step,
            cursor: self.step,
        }
    }

    pub fn window_of_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let steps = self.steps_window(count, shown).visible_items();
        (steps.start, steps.end)
    }
}

impl PatternPage<'_> {
    pub fn cursor_step(&self) -> usize {
        self.view.step.min(self.step_count().saturating_sub(1))
    }

    /// The view with its cursor on the pattern and scrolled to show it in a body of a size, the Degree gauge fitted to
    /// the lines of the screen there are for the steps' grid.
    pub fn laid_out(&self, body: Size, gauge_room: usize) -> PatternView {
        let clamped = PatternView { step: self.cursor_step(), ..self.view.clone() };
        let page = PatternPage { view: &clamped, ..*self };
        let mut view = clamped.clone();
        let shown = self.shown();
        if shown == PatternShown::KitGrid {
            page.scroll_kit_to_cursor(&mut view, body);
            return view;
        }
        let roll = Roll::of(self.document.scope(), self.name);
        let label_width = page.label_width(&roll);
        let count = roll.pattern.step_count() as usize;
        let steps_shown = visible_step_count(body.width, label_width);
        view.first_step = clamped.steps_window(count, steps_shown).visible_items().start;
        match shown {
            PatternShown::Steps => page.scroll_rows_to_cursor(&mut view, body.height, gauge_room),
            PatternShown::PianoRoll => scroll_roll_to_cursor(&mut view, &roll, body.height),
            PatternShown::KitGrid => {}
        }
        view
    }

    fn scroll_rows_to_cursor(&self, view: &mut PatternView, room: usize, gauge_room: usize) {
        let mut rows = self.rows();
        rows.fit_gauge(gauge_room);
        view.rows.gauge_rows = rows.gauge_rows;
        let (place, _) = self.view.row_cursor(&rows);
        view.rows.row = place;
        view.rows.first_row = rows.scroll_to_row(room, place, self.view.rows.first_row);
    }
}

fn scroll_roll_to_cursor(view: &mut PatternView, roll: &Roll<'_>, room: usize) {
    let rows = roll.rows();
    let pitch = view.cursor_pitch(roll, &rows);
    view.roll.pitch = Some(pitch);
    let span =
        PitchSpan { rows: &rows, pitch, room: room.saturating_sub(LINES_AROUND_ROWS).max(1) };
    view.roll.scroll_top_pitch(roll, &span);
}
