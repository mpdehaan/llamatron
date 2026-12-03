// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the headings and rows of a list page.

use llamatron_strings::marks;

use crate::screen::drawing::{cursor_mark, cursor_text, fit_aligned, Style};
use crate::screen::text::{cell_width, Text};
use crate::widgets::panels::table::TableColumn;

const MARK_AND_GAPS: usize = 3;
const MIN_NAME_WIDTH: usize = 8;

pub struct ListTable<'a> {
    pub columns: &'a [TableColumn<'static>],
    pub widths: Vec<usize>,
}

impl<'a> ListTable<'a> {
    pub fn across(
        columns: &'a [TableColumn<'static>],
        name_width: Option<usize>,
        width: usize,
    ) -> ListTable<'a> {
        let fixed_width: usize = columns
            .iter()
            .filter_map(|column| column.width)
            .map(|width| width + 1)
            .sum();
        let mut flexible_width = width
            .saturating_sub(fixed_width + MARK_AND_GAPS)
            .max(MIN_NAME_WIDTH);
        if let (Some(max_width), true) = (name_width, columns.len() > 1) {
            flexible_width = flexible_width.min(max_width);
        }
        let widths = columns
            .iter()
            .map(|column| column.width.unwrap_or(flexible_width))
            .collect();
        ListTable { columns, widths }
    }

    pub fn heading_lines(&self) -> Vec<Text> {
        let headings: Vec<String> = self
            .columns
            .iter()
            .map(|column| column.heading.to_string())
            .collect();
        let selected = false;
        vec![self.row(&headings, Style::BOLD, selected), Text::default()]
    }

    pub fn row(&self, values: &[String], style: &str, selected: bool) -> Text {
        let mut line = Text::styled("", style);
        line.append_text(&cursor_text(selected));
        for ((value, width), column) in values.iter().zip(&self.widths).zip(self.columns) {
            line.append(
                &format!("{} ", fit_aligned(value, *width, column.align)),
                Style::PLAIN,
            );
        }
        line
    }

    /// Draws the row being moved. The name's brackets replace spaces so that nothing shifts.
    pub fn moving_row(&self, values: &[String], style: &str) -> Text {
        let selected = true;
        let mark = cursor_mark(selected);
        let mut line = Text::styled("", style);
        line.append(mark.trim_end(), Style::CURSOR);
        line.append(marks::MSG_MOVING_OPEN, Style::PLAIN);
        let cells = values.iter().zip(&self.widths).zip(self.columns);
        for (column, ((value, width), place)) in cells.enumerate() {
            let shown = fit_aligned(value, *width, place.align);
            if column > 0 {
                line.append(&format!("{shown} "), Style::PLAIN);
                continue;
            }
            line.append(&close_after_name(&shown, *width), Style::BOLD);
        }
        line
    }
}

fn close_after_name(shown: &str, width: usize) -> String {
    let end = cell_width(shown.trim_end());
    if end >= width {
        return format!("{shown}{}", marks::MSG_MOVING_CLOSE);
    }
    let characters: Vec<char> = shown.chars().collect();
    let before: String = characters[..end].iter().collect();
    let after: String = characters[end + 1..].iter().collect();
    format!("{before}{}{after} ", marks::MSG_MOVING_CLOSE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::drawing::Align;

    const COLUMNS: [TableColumn<'static>; 2] = [
        TableColumn {
            heading: "NAME",
            width: None,
            align: Align::Left,
            picks: false,
        },
        TableColumn {
            heading: "USES",
            width: Some(4),
            align: Align::Right,
            picks: false,
        },
    ];

    #[test]
    fn a_lists_rows_line_up_under_its_headings_and_a_carried_row_keeps_its_width() {
        let width = 40;
        let name_room = 12;
        let table = ListTable::across(&COLUMNS, Some(name_room), width);
        assert_eq!(table.widths[0], name_room);
        let name = "bass";
        let uses = 3;
        let values = vec![name.to_string(), uses.to_string()];
        let not_selected = false;
        let row = table.row(&values, Style::PLAIN, not_selected);
        let headings = table.heading_lines();
        let heading_and_blank = 2;
        assert_eq!(headings.len(), heading_and_blank);
        assert_eq!(row.cell_len(), headings[0].cell_len());
        let moving_row = table.moving_row(&values, Style::PLAIN);
        assert_eq!(moving_row.cell_len(), row.cell_len());
        assert!(moving_row.text().contains(marks::MSG_MOVING_OPEN));
        assert!(moving_row.text().contains(marks::MSG_MOVING_CLOSE));
    }
}
