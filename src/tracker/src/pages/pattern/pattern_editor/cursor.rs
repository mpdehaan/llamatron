// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves the pattern editor's cursors, and scrolls each view to show its cursor.

use super::roll::Roll;
use super::{PatternEditor, View, LEGEND_LINES, LINES_AROUND_ROWS};
use crate::keys::stepping::{stepped_place, Direction, Step};
use crate::music::patterns::{self};
use crate::page_core::app::App;
use crate::page_core::page::header_lines;
use crate::page_core::typed_digits::TypedDigits;
use crate::pages::pattern::rows_view::{RowName, Rows};
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::grids::pattern_grid::CELL_WIDTH;
use crate::widgets::panels::tree_view::heading_from;
use crate::widgets::viewport::{ScrollingList, VariableSizeList};

#[derive(Default)]
pub(super) struct RowsCursor {
    pub(super) row: usize,
    pub(super) first_row: usize,
    pub(super) gauge_rows: usize,
    pub(super) typed: TypedDigits,
}

#[derive(Default)]
pub(super) struct RollCursor {
    pub(super) pitch: Option<i64>,
    top_pitch: Option<i64>,
}

pub(super) struct PitchSpan<'a> {
    pub(super) rows: &'a [i64],
    pub(super) pitch: i64,
    pub(super) room: usize,
}

impl RollCursor {
    fn scroll_top_pitch(&mut self, roll: &Roll<'_>, span: &PitchSpan<'_>) {
        let PitchSpan { rows, pitch, room } = *span;
        let cursor = rows.iter().position(|row| *row == pitch).unwrap_or(0);
        let top_pitch = self
            .top_pitch
            .unwrap_or_else(|| rows[cursor.saturating_sub(room / 2)]);
        let top = rows
            .iter()
            .position(|row| *row <= top_pitch)
            .unwrap_or(cursor);
        let window = VariableSizeList {
            item_count: rows.len(),
            visible_size: room,
            size_of: &|places| lines_for(roll, &rows[places]),
        };
        self.top_pitch = Some(rows[window.scroll_to_cursor(top, Some(cursor))]);
    }

    pub(super) fn visible_pitches(&self, roll: &Roll<'_>, span: &PitchSpan<'_>) -> Vec<i64> {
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

impl PatternEditor {
    pub(super) fn cursor_step(&self, app: &App) -> usize {
        self.step.min(self.step_count(app).saturating_sub(1))
    }

    pub(super) fn cursor_pitch(&self, roll: &Roll<'_>, rows: &[i64]) -> i64 {
        let pitch = match self.roll.pitch {
            Some(pitch) => pitch,
            None => patterns::note_steps(roll.pattern)
                .first()
                .and_then(|step| roll.pitch_of(*step))
                .unwrap_or(roll.default_octave * roll.per_octave),
        };
        roll.snap_to_row(roll.clamp_pitch(pitch), rows)
    }

    pub(super) fn row_cursor(&self, rows: &Rows<'_>) -> (usize, RowName) {
        let reachable_rows = rows.reachable_rows();
        let place = self.rows.row.min(reachable_rows.len() - 1);
        (place, reachable_rows[place].clone())
    }

    pub(super) fn visible_step_count(&self, width: usize, label_width: usize) -> usize {
        (width.saturating_sub(label_width + LABEL_GAP) / (CELL_WIDTH + 1)).max(1)
    }

    fn steps_window(&self, count: usize, shown: usize) -> ScrollingList {
        ScrollingList {
            item_count: count,
            visible_count: shown,
            previous_first: self.first_step,
            cursor: self.step,
        }
    }

    pub(super) fn window_of_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let steps = self.steps_window(count, shown).visible_items();
        (steps.start, steps.end)
    }

    pub(super) fn clamp_cursor_and_scroll(&mut self, app: &App, width: usize, room: usize) {
        self.step = self.cursor_step(app);
        if self.view(app) == View::Kit {
            self.scroll_kit_to_cursor(app, width, room);
            return;
        }
        let roll = Roll::of(app, &self.name);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.step_count() as usize;
        let shown = self.visible_step_count(width, label_width);
        let first = self.steps_window(count, shown).visible_items().start;
        self.first_step = first;
        match self.view(app) {
            View::Rows => self.scroll_rows_to_cursor(app, room),
            View::Roll => self.scroll_roll_to_cursor(&roll, room),
            View::Kit => {}
        }
    }

    fn scroll_rows_to_cursor(&mut self, app: &App, room: usize) {
        let mut rows = self.rows(app);
        let screen_height = app.screen.height;
        rows.fit_gauge(
            screen_height,
            header_lines(self, screen_height),
            LEGEND_LINES,
        );
        self.rows.gauge_rows = rows.gauge_rows;
        let (place, _) = self.row_cursor(&rows);
        self.rows.row = place;
        let first = rows.scroll_to_row(room, place, self.rows.first_row);
        self.rows.first_row = first;
    }

    fn scroll_roll_to_cursor(&mut self, roll: &Roll<'_>, room: usize) {
        let rows = roll.rows();
        let pitch = self.cursor_pitch(roll, &rows);
        self.roll.pitch = Some(pitch);
        let span = PitchSpan {
            rows: &rows,
            pitch,
            room: room.saturating_sub(LINES_AROUND_ROWS).max(1),
        };
        self.roll.scroll_top_pitch(roll, &span);
    }

    pub(super) fn move_rows(&mut self, app: &App, key: &str) {
        let Some(direction) = Direction::of_key(key) else {
            return;
        };
        if direction.is_vertical() {
            let count = self.rows(app).reachable_rows().len();
            let row = stepped_place(self.rows.row, count, direction.step());
            self.rows.row = row;
        } else {
            let step = stepped_place(self.step, self.step_count(app), direction.step());
            self.step = step;
        }
    }

    pub(super) fn jump_to_end(&mut self, app: &App, step: Step) {
        let last = self.step_count(app).saturating_sub(1);
        let end = match step {
            Step::Back => 0,
            Step::Forward => last,
        };
        self.step = end;
    }

    pub(super) fn jump_section(&mut self, app: &App, step: Step) {
        let rows = self.rows(app);
        let headings: Vec<usize> = rows
            .reachable_rows()
            .iter()
            .enumerate()
            .filter(|(_, row)| matches!(row, RowName::Section(_)))
            .map(|(place, _)| place)
            .collect();
        if let Some(found) = heading_from(&headings, self.rows.row, step) {
            self.rows.row = found;
        }
    }

    pub(super) fn move_roll(&mut self, app: &App, key: &str) {
        let Some(direction) = Direction::of_key(key) else {
            return;
        };
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.cursor_pitch(&roll, &rows);
        if direction.is_vertical() {
            let place = rows.iter().position(|row| *row == pitch).unwrap_or(0);
            let moved = stepped_place(place, rows.len(), direction.step());
            self.roll.pitch = rows.get(moved).copied();
        } else {
            let step = stepped_place(self.step, self.step_count(app), direction.step());
            self.step = step;
        }
    }
}
