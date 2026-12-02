// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A table: rows of cells under their columns' headings, each row led by what names it, each column its own width or
//! the room the others leave, a picker's column ending in its dim mark, and the cursor on a row or on one of its cells,
//! its mark kept in its place so that nothing shifts as it moves.

use llamatron_strings::marks;

use crate::screen::drawing::{cursor_mark, cursor_text, fit, fit_aligned, Align, Style, SPACE};
use crate::screen::text::{cell_width, Text};

/// A column of a table or a list: its heading, its width, or None for the room the other columns leave, how its values
/// stand in it, and whether ENTER opens a picker there, which its mark after each value shows.
pub struct TableColumn<'a> {
    pub heading: &'a str,
    pub width: Option<usize>,
    pub align: Align,
    pub picks: bool,
}

impl<'a> TableColumn<'a> {
    /// A column as wide as its heading or its widest value, a picker's with room for its suffix, every value it can
    /// show counted, so that it never moves as its values change (`UX_DRAWING.md`'s `SP6`).
    pub fn fitting(heading: &'a str, values: &[String], picks: bool) -> TableColumn<'a> {
        let suffix = if picks {
            cell_width(&picker_suffix())
        } else {
            0
        };
        let widest = values.iter().map(|value| cell_width(value) + suffix).max();
        let width = widest.unwrap_or(0).max(cell_width(heading));
        TableColumn {
            heading,
            width: Some(width),
            align: Align::Left,
            picks,
        }
    }
}

/// Each column's width, none for one taking the room the others leave.
pub fn widths(columns: &[TableColumn<'_>]) -> Vec<usize> {
    columns
        .iter()
        .map(|column| column.width.unwrap_or(0))
        .collect()
}

/// What follows a picker's value in a settings table's cell: a space and the picker's mark (`UX_DRAWING.md`'s `SP6`).
pub fn picker_suffix() -> String {
    format!("{SPACE}{}", marks::MSG_PICKER_MARK)
}

/// One cell's value as shown, and its style.
pub struct TableCell {
    pub text: String,
    pub style: &'static str,
}

/// A row: what leads it, such as its number, in its style, then its cells.
pub struct TableRow {
    pub lead: String,
    pub lead_style: &'static str,
    pub cells: Vec<TableCell>,
}

/// Where a table's cursor stands: on a whole row, its mark before the row, or on one cell, each cell keeping room for
/// a mark before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableCursor {
    Row(Option<usize>),
    Cell(Option<(usize, usize)>),
}

/// A table of rows under its columns.
pub struct Table<'a> {
    pub columns: &'a [TableColumn<'a>],
    pub rows: Vec<TableRow>,
    pub cursor: TableCursor,
}

impl Table<'_> {
    /// The rows' lines across a width.
    pub fn lines(&self, width: usize) -> Vec<Text> {
        (0..self.rows.len())
            .map(|row| self.row_line(row, width))
            .collect()
    }

    /// The headings, dim, each over the place its column's values start.
    pub fn heading_line(&self, width: usize) -> Text {
        let mark_room = SPACE.repeat(mark_width());
        let lead = self.rows.first().map_or(0, |row| cell_width(&row.lead));
        let mut line = Text::default();
        line.append(&SPACE.repeat(lead + mark_room.len()), Style::PLAIN);
        let mut headings = String::new();
        let last = self.columns.len().saturating_sub(1);
        for (place, column) in self.columns.iter().enumerate() {
            if matches!(self.cursor, TableCursor::Cell(_)) && place > 0 {
                headings.push_str(&mark_room);
            }
            if place == last {
                headings.push_str(column.heading);
            } else {
                headings.push_str(&fit(column.heading, self.width_of(place, width, lead)));
            }
        }
        line.append(&headings, Style::DIM);
        line
    }

    /// How wide a column's values are across a width: its own, or what the lead, the marks and the other columns leave.
    fn width_of(&self, place: usize, width: usize, lead: usize) -> usize {
        let column = &self.columns[place];
        if let Some(own) = column.width {
            return own;
        }
        let mark = mark_width();
        let marks = match self.cursor {
            TableCursor::Row(_) => mark,
            TableCursor::Cell(_) => mark * self.columns.len(),
        };
        let fixed: usize = self.columns.iter().filter_map(|other| other.width).sum();
        width.saturating_sub(lead + marks + fixed)
    }

    /// Whether the cursor's mark stands before a row, or before one of its cells.
    fn marked(&self, row: usize, column: Option<usize>) -> bool {
        match (self.cursor, column) {
            (TableCursor::Row(at), None) => at == Some(row),
            (TableCursor::Cell(at), Some(column)) => at == Some((row, column)),
            _ => false,
        }
    }

    /// One row's line: the mark and lead, then each cell fitted to its column, a picker's ending in its mark.
    fn row_line(&self, row: usize, width: usize) -> Text {
        let shown = &self.rows[row];
        let lead = cell_width(&shown.lead);
        let mut line = Text::default();
        // A row's mark is drawn in the row's own style, so that a picked row is bold from its mark on.
        if let TableCursor::Row(_) = self.cursor {
            line.append_text(&cursor_text(self.marked(row, None)));
        }
        line.append(&shown.lead, shown.lead_style);
        for (place, cell) in shown.cells.iter().enumerate() {
            if let TableCursor::Cell(_) = self.cursor {
                line.append_text(&cursor_text(self.marked(row, Some(place))));
            }
            let room = self.width_of(place, width, lead);
            line.append_text(&self.cell_text(cell, room, place));
        }
        line
    }

    /// A cell fitted to its column's width, a picker's column keeping room for its dim mark after the value.
    fn cell_text(&self, cell: &TableCell, room: usize, place: usize) -> Text {
        let picks = self.columns[place].picks;
        let value_room = if picks {
            room.saturating_sub(cell_width(marks::MSG_PICKER_MARK))
        } else {
            room
        };
        // Appended to an empty text, so that the picker's mark takes none of the value's style.
        let mut text = Text::default();
        let align = self.columns[place].align;
        text.append(&fit_aligned(&cell.text, value_room, align), cell.style);
        if picks {
            text.append(marks::MSG_PICKER_MARK, Style::DIM);
        }
        text
    }
}

/// The room a cursor's mark takes, wherever the cursor is.
fn mark_width() -> usize {
    let away = false;
    cell_width(cursor_mark(away))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE_WIDTH: usize = 12;
    const COLUMNS: [TableColumn<'static>; 2] = [
        TableColumn {
            heading: "NAME",
            width: None,
            align: Align::Left,
            picks: false,
        },
        TableColumn {
            heading: "NOTE",
            width: Some(NOTE_WIDTH),
            align: Align::Left,
            picks: true,
        },
    ];

    fn row(lead: &str, name: &str, note: &str) -> TableRow {
        TableRow {
            lead: lead.to_string(),
            lead_style: Style::PLAIN,
            cells: vec![
                TableCell {
                    text: name.to_string(),
                    style: Style::PLAIN,
                },
                TableCell {
                    text: note.to_string(),
                    style: Style::DIM,
                },
            ],
        }
    }

    #[test]
    fn a_tables_rows_keep_their_width_wherever_the_cursor_is() {
        let width = 40;
        let rows = vec![row(" 0  ", "Legato", "C0"), row(" 1  ", "Staccato", "C#0")];
        let on_name = Table {
            columns: &COLUMNS,
            rows,
            cursor: TableCursor::Cell(Some((0, 0))),
        };
        let lines = on_name.lines(width);
        assert_eq!(lines[0].cell_len(), lines[1].cell_len());
        assert_eq!(lines[0].cell_len(), width);
        let here = true;
        assert!(lines[0].text().contains(cursor_mark(here)));
        assert!(!lines[1].text().contains(cursor_mark(here)));
        let heading = on_name.heading_line(width);
        assert!(heading.text().contains(COLUMNS[1].heading));
    }

    /// A column fitted to its values is as wide as its heading or its widest value, a picker's with room for its suffix,
    /// every value counted whichever one a cell shows now.
    #[test]
    fn a_fitted_column_is_as_wide_as_its_widest_value_or_heading() {
        let (wide, narrow) = ("a long value", "x");
        let heading = "Heading of a column";
        let (picks, does_not_pick) = (true, false);
        let values = [wide.to_string(), narrow.to_string()];
        let columns = [
            TableColumn::fitting(narrow, &values, picks),
            TableColumn::fitting(heading, &[narrow.to_string()], does_not_pick),
        ];
        let expected = [
            cell_width(wide) + cell_width(&picker_suffix()),
            cell_width(heading),
        ];
        assert_eq!(widths(&columns), expected);
    }
}
