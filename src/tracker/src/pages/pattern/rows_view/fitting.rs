// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the rows view fits its page: the height its rows take, the Degree gauge fitted to the screen, and the rows
//! shown from the first scrolled one.

use llamatron_model::schema::tables::file_format::Row;

use super::{RowName, Rows, LINES_AROUND_GRID, PINNED_ROWS, STATUS_AND_RULE};

impl<'a> Rows<'a> {
    // The drawing.
    /// Each row with whether a rule is drawn over it.
    pub(super) fn row_blocks(&self, rows: &[RowName]) -> Vec<(RowName, bool)> {
        let mut blocks = Vec::new();
        let mut after_rule = false;
        for row in rows {
            blocks.push((row.clone(), self.rule_before(row) && !after_rule));
            after_rule = self.rule_after(row);
        }
        blocks
    }

    fn rows_height(&self, rows: &[RowName]) -> usize {
        self.row_blocks(rows)
            .iter()
            .map(|(row, before)| {
                self.height(row) + usize::from(*before) + usize::from(self.rule_after(row))
            })
            .sum()
    }

    fn window_height(&self, rows: &[RowName]) -> usize {
        let first = rows.first().is_some_and(|row| self.rule_before(row));
        let last = rows.last().is_some_and(|row| self.rule_after(row));
        self.rows_height(rows) - usize::from(first) - usize::from(last)
    }

    /// The lines the grid always has besides the gauge's rows and the scrolled rows.
    fn fixed_lines(&self) -> usize {
        let pinned = self.rows_height(&[RowName::Row(Row::DEGREE), RowName::Row(Row::OCTAVE)]);
        let gauge = if self.has_gauge() {
            self.visible_row_count()
        } else {
            0
        };
        LINES_AROUND_GRID + pinned - gauge
    }

    /// How many rows the gauge is drawn with: all of them where there's room, else what leaves room for the tallest scrolled row.
    pub fn fit_gauge(&mut self, screen_height: usize, header_lines: usize, legend_lines: usize) {
        let reachable = self.reachable();
        let scrolled = &reachable[PINNED_ROWS..];
        let tallest = scrolled
            .iter()
            .map(|row| self.window_height(&[scrolled[0].clone(), row.clone()]))
            .max()
            .unwrap_or(1);
        self.gauge_rows = self.full_rows();
        let room = screen_height as i64
            - header_lines as i64
            - STATUS_AND_RULE as i64
            - legend_lines as i64
            - self.fixed_lines() as i64
            - tallest as i64;
        self.gauge_rows = room.clamp(0, self.full_rows() as i64) as usize;
    }

    /// The lines the scrolled rows have under the pinned ones and the gauge.
    fn scroll_room(&self, height: usize) -> usize {
        let gauge = if self.has_gauge() {
            self.visible_row_count()
        } else {
            0
        };
        (height as i64 - self.fixed_lines() as i64 - gauge as i64).max(1) as usize
    }

    /// The first scrolled row shown, moved from where it was only as far as keeps the cursor's row in sight.
    pub fn scrolled_first(&self, height: usize, cursor: usize, first: usize) -> usize {
        let reachable = self.reachable();
        let rows = &reachable[PINNED_ROWS..];
        let room = self.scroll_room(height);
        let place = cursor.checked_sub(PINNED_ROWS);
        let mut first = first;
        if let Some(place) = place {
            first = first.min(place);
        }
        first = first.min(rows.len().saturating_sub(1));
        while let Some(place) = place {
            if self.window_height(&rows[first..=place]) > room && first < place {
                first += 1;
            } else {
                break;
            }
        }
        first
    }

    /// The scrolled rows that fit under the pinned ones, from the first shown.
    pub fn shown_from(&self, height: usize, first: usize) -> Vec<RowName> {
        let reachable = self.reachable();
        let rows = &reachable[PINNED_ROWS..];
        let room = self.scroll_room(height);
        let first = first.min(rows.len().saturating_sub(1));
        let mut shown: Vec<RowName> = Vec::new();
        for row in &rows[first..] {
            let mut trial = shown.clone();
            trial.push(row.clone());
            if self.window_height(&trial) > room && !shown.is_empty() {
                break;
            }
            shown.push(row.clone());
        }
        shown
    }
}
