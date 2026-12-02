// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list page's drawing: its table, and the lines the page shows over it.

use llamatron_strings::marks;

use super::{CursorMark, ListPage, Listing, HEADING_LINES};
use crate::page_core::app::App;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::panels::list::ListTable;
use crate::widgets::viewport::Window;

impl<L: Listing> ListPage<L> {
    /// The list's columns laid out across a width.
    fn table(&self, width: usize) -> ListTable<'_> {
        ListTable::across(
            self.listing.columns(),
            self.listing.name_column_width(),
            width,
        )
    }

    /// The list's headings and the rows that fit under them, the cursor's row marked where the cursor is on the list.
    pub(super) fn table_lines(&self, app: &App, size: Size, mark: CursorMark) -> Vec<Text> {
        let table = self.table(size.width);
        let mut lines = self.listing.lines_above(app);
        let height = size.height.saturating_sub(lines.len());
        lines.extend(table.heading_lines());
        let rows = self.rows_with_plus(app);
        let matches = self.matches(app);
        if matches.is_empty() {
            return lines;
        }
        let room = height.saturating_sub(HEADING_LINES).max(1);
        let cursor = self.list.place();
        let at = matches
            .iter()
            .position(|place| *place == cursor)
            .unwrap_or(0);
        let start = Window::centered_on(matches.len(), at, room).start;
        let empty = vec![String::new(); self.listing.columns().len().saturating_sub(1)];
        for place in matches.iter().skip(start).take(room) {
            let (values, style) = match &rows[*place] {
                Some(row) => (row.cells.clone(), self.listing.row_style(app, &row.key)),
                None => {
                    let mut plus = vec![marks::MSG_NEW_ROW.to_string()];
                    plus.extend(empty.iter().cloned());
                    (plus, Style::PLAIN.to_string())
                }
            };
            let selected = mark == CursorMark::Shown && *place == cursor;
            if selected && self.move_mode.is_carrying() {
                lines.push(table.carried(&values, &style));
            } else {
                lines.push(table.row(&values, &style, selected));
            }
        }
        lines
    }
}
