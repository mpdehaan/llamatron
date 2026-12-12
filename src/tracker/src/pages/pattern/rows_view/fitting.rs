// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Fits the Degree gauge to the screen, and scrolls the rows under it.

use llamatron_model::file::constants::file_format::PatternRowWords;

use super::{RowName, RowsViewInputs, LINES_AROUND_GRID, PINNED_ROWS, STATUS_AND_RULE};
use crate::widgets::viewport::VariableSizeList;

impl<'a> RowsViewInputs<'a> {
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

    fn fixed_lines(&self) -> usize {
        let pinned = self.rows_height(&[
            RowName::Row(PatternRowWords::DEGREE),
            RowName::Row(PatternRowWords::OCTAVE),
        ]);
        let gauge = if self.has_gauge() { self.visible_row_count() } else { 0 };
        LINES_AROUND_GRID + pinned - gauge
    }

    pub(crate) fn fit_gauge(
        &mut self,
        screen_height: usize,
        header_lines: usize,
        legend_lines: usize,
    ) {
        let reachable_rows = self.reachable_rows();
        let scrolled = &reachable_rows[PINNED_ROWS..];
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

    fn scroll_room(&self, height: usize) -> usize {
        let gauge = if self.has_gauge() { self.visible_row_count() } else { 0 };
        (height as i64 - self.fixed_lines() as i64 - gauge as i64).max(1) as usize
    }

    pub(crate) fn scroll_to_row(&self, height: usize, cursor: usize, first: usize) -> usize {
        let reachable_rows = self.reachable_rows();
        let rows = &reachable_rows[PINNED_ROWS..];
        let window = VariableSizeList {
            item_count: rows.len(),
            visible_size: self.scroll_room(height),
            size_of: &|places| self.window_height(&rows[places]),
        };
        window.scroll_to_cursor(first, cursor.checked_sub(PINNED_ROWS))
    }

    pub(crate) fn visible_rows_from(&self, height: usize, first: usize) -> Vec<RowName> {
        let reachable_rows = self.reachable_rows();
        let rows = &reachable_rows[PINNED_ROWS..];
        let window = VariableSizeList {
            item_count: rows.len(),
            visible_size: self.scroll_room(height),
            size_of: &|places| self.window_height(&rows[places]),
        };
        let first = first.min(rows.len().saturating_sub(1));
        rows[window.visible_items(first)].to_vec()
    }
}
