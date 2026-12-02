// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's cursors: where each view's cursor stands, how the arrows move it, and how the layout step
//! keeps the cursor's step, row and pitch in sight.

use llamatron_names::units::HALVES;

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
use crate::widgets::viewport::{self, Follow};

/// Where the rows view's cursor is: its place among the rows it can reach, the first scrolled row shown, the rows the
/// Degree gauge takes, and the digits typed into the cursor's cell, so that a second digit makes a number with the first.
#[derive(Default)]
pub(super) struct RowsCursor {
    pub(super) row: usize,
    pub(super) first_row: usize,
    pub(super) gauge_rows: usize,
    pub(super) typed: TypedDigits,
}

/// Where the piano roll's cursor is: the pitch it is on and the pitch at the top of the roll, None until the roll first
/// shows the pattern.
#[derive(Default)]
pub(super) struct RollCursor {
    pub(super) pitch: Option<i64>,
    top_pitch: Option<i64>,
}

/// The pitches the roll can show, highest first, the cursor's pitch among them, and the lines the roll has room for.
pub(super) struct PitchSpan<'a> {
    pub(super) rows: &'a [i64],
    pub(super) pitch: i64,
    pub(super) room: usize,
}

impl RollCursor {
    /// Settle the pitch at the top of the roll, moved from where it was only as far as keeps the cursor's pitch in
    /// sight.
    fn scroll_top_pitch(&mut self, roll: &Roll<'_>, span: &PitchSpan<'_>) {
        let PitchSpan { rows, pitch, room } = *span;
        let cursor = rows.iter().position(|row| *row == pitch).unwrap_or(0);
        let top_pitch = self
            .top_pitch
            .unwrap_or_else(|| rows[cursor.saturating_sub(room / HALVES)]);
        let mut top = rows
            .iter()
            .position(|row| *row <= top_pitch)
            .unwrap_or(cursor)
            .min(cursor);
        while lines_for(roll, &rows[top..=cursor]) > room && top < cursor {
            top += 1;
        }
        self.top_pitch = Some(rows[top]);
    }

    /// The pitches shown, from the one at the top, as many as there is room for.
    pub(super) fn visible_pitches(&self, roll: &Roll<'_>, span: &PitchSpan<'_>) -> Vec<i64> {
        let PitchSpan { rows, room, .. } = *span;
        let top_pitch = self.top_pitch.unwrap_or(rows[0]);
        let top = rows.iter().position(|row| *row <= top_pitch).unwrap_or(0);
        let mut shown: Vec<i64> = Vec::new();
        for row in &rows[top..] {
            let mut trial = shown.clone();
            trial.push(*row);
            if lines_for(roll, &trial) > room && !shown.is_empty() {
                break;
            }
            shown.push(*row);
        }
        shown
    }
}

/// The lines pitches take on the roll: one each, and a rule after each but the last that starts an octave.
fn lines_for(roll: &Roll<'_>, pitches: &[i64]) -> usize {
    let ruled = pitches[..pitches.len().saturating_sub(1)]
        .iter()
        .filter(|each| roll.starts_an_octave(**each))
        .count();
    pitches.len() + ruled
}

impl PatternEditor {
    /// The cursor's step, on the pattern however it shrank.
    pub(super) fn cursor_step(&self, app: &App) -> usize {
        self.step.min(self.step_count(app).saturating_sub(1))
    }

    /// The roll's cursor pitch: the pattern's first note, or the root in the default octave, the first time, and on a row.
    pub(super) fn cursor_pitch(&self, roll: &Roll<'_>, rows: &[i64]) -> i64 {
        let pitch = match self.roll.pitch {
            Some(pitch) => pitch,
            None => patterns::note_steps(roll.pattern)
                .first()
                .and_then(|step| roll.pitch_of(*step))
                .unwrap_or(roll.default_octave * roll.per_octave),
        };
        roll.snapped(roll.clamped(pitch), rows)
    }

    pub(super) fn row_cursor(&self, rows: &Rows<'_>) -> (usize, RowName) {
        let reachable = rows.reachable();
        let place = self.rows.row.min(reachable.len() - 1);
        (place, reachable[place].clone())
    }

    pub(super) fn visible_step_count(&self, width: usize, label_width: usize) -> usize {
        (width.saturating_sub(label_width + LABEL_GAP) / (CELL_WIDTH + 1)).max(1)
    }

    /// The window of steps a width shows, from the first step shown, keeping the cursor's step in it.
    fn steps_window(&self, count: usize, shown: usize) -> viewport::Window {
        viewport::Window {
            count,
            room: shown,
            start: self.first_step,
            important: self.step,
        }
    }

    /// The first and last steps shown, from the first the layout settled on.
    pub(super) fn window_of_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let steps = self.steps_window(count, shown).shown(Follow::LeastScroll);
        (steps.start, steps.end)
    }

    /// The cursor kept on the pattern as it changes, and each part of the view showing scrolled to keep it in sight,
    /// at the room the body has.
    pub(super) fn clamp_cursor_and_scroll(&mut self, app: &App, width: usize, room: usize) {
        self.step = self.cursor_step(app);
        let roll = Roll::of(app, &self.name);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.step_count() as usize;
        let shown = self.visible_step_count(width, label_width);
        let first = self
            .steps_window(count, shown)
            .shown(Follow::LeastScroll)
            .start;
        self.first_step = first;
        match self.view(app) {
            View::Rows => self.scroll_rows_to_cursor(app, room),
            View::Roll => self.scroll_roll_to_cursor(&roll, room),
        }
    }

    /// The Degree gauge fitted to the screen, the row kept among the rows the cursor can reach, and the rows scrolled
    /// to keep it in sight.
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
        let first = rows.scrolled_first(room, place, self.rows.first_row);
        self.rows.first_row = first;
    }

    /// The roll's cursor pitch kept on a row, and the pitches scrolled to keep it in sight.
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

    /// An arrow in the rows view: Left and Right to the step beside, Up and Down to the row above or below.
    pub(super) fn move_rows(&mut self, app: &App, key: &str) {
        let Some(direction) = Direction::of_key(key) else {
            return;
        };
        if direction.is_vertical() {
            let count = self.rows(app).reachable().len();
            let row = stepped_place(self.rows.row, count, direction.step());
            self.rows.row = row;
        } else {
            let step = stepped_place(self.step, self.step_count(app), direction.step());
            self.step = step;
        }
    }

    /// Home or End: the cursor to the pattern's first step, or its last.
    pub(super) fn jump_to_end(&mut self, app: &App, step: Step) {
        let last = self.step_count(app).saturating_sub(1);
        let end = match step {
            Step::Back => 0,
            Step::Forward => last,
        };
        self.step = end;
    }

    /// Move the cursor to the next section's heading, or the one before, stopping at the first and the last.
    pub(super) fn jump_section(&mut self, app: &App, step: Step) {
        let rows = self.rows(app);
        let headings: Vec<usize> = rows
            .reachable()
            .iter()
            .enumerate()
            .filter(|(_, row)| matches!(row, RowName::Section(_)))
            .map(|(place, _)| place)
            .collect();
        if let Some(found) = heading_from(&headings, self.rows.row, step) {
            self.rows.row = found;
        }
    }

    /// An arrow on the piano roll: Up and Down to the pitch above or below, Left and Right to the step beside.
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
