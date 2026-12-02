// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list page's drawing: its table, under its row of tabs where it has one.

use llamatron_strings::marks;

use super::tabs::chosen_tab;
use super::{ListPage, Listing, HEADING_LINES, INSIDE_ABOVE, INSIDE_BELOW};
use crate::fields::tab_box::TAB_ROW_LINES;
use crate::page_core::app::App;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::widgets::panels::list::ListTable;
use crate::widgets::panels::tab_bar::{boxed_tabs, inner_width, TabBar, TabName};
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

    /// The lines between the header and the status line: the list, inside a row of tabs' box where the page has tabs.
    pub(super) fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let tabs = self.listing.tabs(app);
        if tabs.is_empty() {
            return self.table_lines(app, width, height);
        }
        let room = height.saturating_sub(TAB_ROW_LINES + INSIDE_ABOVE + INSIDE_BELOW + 1);
        let mut lines = vec![Text::default(); INSIDE_ABOVE];
        lines.extend(self.table_lines(app, inner_width(width), room));
        lines.extend(vec![Text::default(); INSIDE_BELOW]);
        let chosen = chosen_tab(app, self.listing.name(), &tabs);
        let shown: Vec<TabName> = tabs.iter().map(|tab| TabName::plain(tab)).collect();
        let bar = TabBar {
            tabs: &shown,
            chosen: tabs.iter().position(|tab| *tab == chosen).unwrap_or(0),
            here: self.on_tabs,
        };
        boxed_tabs(bar, width, &lines)
    }

    /// The list's headings and the rows that fit under them, the cursor's row marked.
    fn table_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let table = self.table(width);
        let mut lines = self.listing.lines_above(app);
        let height = height.saturating_sub(lines.len());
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
            let selected = !self.on_tabs && *place == cursor;
            if selected && self.move_mode.is_carrying() {
                lines.push(table.carried(&values, &style));
            } else {
                lines.push(table.row(&values, &style, selected));
            }
        }
        lines
    }
}
