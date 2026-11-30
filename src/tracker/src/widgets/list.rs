// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list's table: its columns, each its own width or the room left for the names, a bold heading row and a blank line
//! over the rows, each row the cursor's mark and its values fitted to their columns, and a row Move mode carries drawn
//! with its name between `<` and `>`.

use llamatron_strings::marks;

use crate::drawing::{cursor_mark, fit_aligned, Align, Style};
use crate::text::{cell_width, Text};

/// The cursor's mark and the gaps around a list's columns, and the narrowest a name's column becomes.
const MARK_AND_GAPS: usize = 3;
const NARROWEST_NAME: usize = 8;

/// A column of a list: its heading, its width, or None for the names' room, and how its values stand in it.
pub struct ListColumn {
    pub heading: &'static str,
    pub width: Option<usize>,
    pub align: Align,
}

/// A list's columns laid out across a width.
pub struct ListTable<'a> {
    pub columns: &'a [ListColumn],
    pub sizes: Vec<usize>,
}

impl<'a> ListTable<'a> {
    /// The columns across a width: each its own width where it has one, and what is left for the names', held to a
    /// name's room where one is given.
    pub fn across(
        columns: &'a [ListColumn],
        name_width: Option<usize>,
        width: usize,
    ) -> ListTable<'a> {
        let fixed: usize = columns
            .iter()
            .filter_map(|column| column.width)
            .map(|size| size + 1)
            .sum();
        let mut flexible = width
            .saturating_sub(fixed + MARK_AND_GAPS)
            .max(NARROWEST_NAME);
        if let (Some(most), true) = (name_width, columns.len() > 1) {
            flexible = flexible.min(most);
        }
        let sizes = columns
            .iter()
            .map(|column| column.width.unwrap_or(flexible))
            .collect();
        ListTable { columns, sizes }
    }

    /// The heading row, bold, then the blank line under it.
    pub fn heading_lines(&self) -> Vec<Text> {
        let headings: Vec<String> = self
            .columns
            .iter()
            .map(|column| column.heading.to_string())
            .collect();
        let selected = false;
        vec![self.row(&headings, Style::BOLD, selected), Text::default()]
    }

    /// One row's line: the cursor's mark, then each column's value fitted to its width.
    pub fn row(&self, values: &[String], style: &str, selected: bool) -> Text {
        let mut line = Text::styled("", style);
        line.append(cursor_mark(selected), Style::PLAIN);
        for ((value, size), column) in values.iter().zip(&self.sizes).zip(self.columns) {
            line.append(
                &format!("{} ", fit_aligned(value, *size, column.align)),
                Style::PLAIN,
            );
        }
        line
    }

    /// A row Move mode carries: its name between < and >, put where the spaces beside it were, so that nothing shifts,
    /// in bold.
    pub fn carried(&self, values: &[String], style: &str) -> Text {
        let selected = true;
        let mark = cursor_mark(selected);
        let mut line = Text::styled("", style);
        line.append(
            &format!("{}{}", &mark[..mark.len() - 1], marks::MSG_MOVING_OPEN),
            Style::PLAIN,
        );
        let cells = values.iter().zip(&self.sizes).zip(self.columns);
        for (column, ((value, size), place)) in cells.enumerate() {
            let shown = fit_aligned(value, *size, place.align);
            if column > 0 {
                line.append(&format!("{shown} "), Style::PLAIN);
                continue;
            }
            line.append(&closed_after(&shown, *size), Style::BOLD);
        }
        line
    }
}

/// A carried name fitted to its column with the closing mark put in the first space after it, or after it where it
/// fills the column.
fn closed_after(shown: &str, size: usize) -> String {
    let end = cell_width(shown.trim_end());
    if end >= size {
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

    const COLUMNS: [ListColumn; 2] = [
        ListColumn {
            heading: "NAME",
            width: None,
            align: Align::Left,
        },
        ListColumn {
            heading: "USES",
            width: Some(4),
            align: Align::Right,
        },
    ];

    #[test]
    fn a_lists_rows_line_up_under_its_headings_and_a_carried_row_keeps_its_width() {
        let width = 40;
        let name_room = 12;
        let table = ListTable::across(&COLUMNS, Some(name_room), width);
        assert_eq!(table.sizes[0], name_room);
        let name = "bass";
        let uses = 3;
        let values = vec![name.to_string(), uses.to_string()];
        let not_selected = false;
        let row = table.row(&values, Style::PLAIN, not_selected);
        let headings = table.heading_lines();
        let heading_and_blank = 2;
        assert_eq!(headings.len(), heading_and_blank);
        assert_eq!(row.cell_len(), headings[0].cell_len());
        let carried = table.carried(&values, Style::PLAIN);
        assert_eq!(carried.cell_len(), row.cell_len());
        assert!(carried.text().contains(marks::MSG_MOVING_OPEN));
        assert!(carried.text().contains(marks::MSG_MOVING_CLOSE));
    }
}
