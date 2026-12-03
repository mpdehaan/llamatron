// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a table of cells with headings and a cursor.

use llamatron_strings::marks;

use crate::screen::drawing::{cursor_mark, cursor_text, fit, fit_aligned, Align, Style, SPACE};
use crate::screen::text::{cell_width, Text};

/// With no width, the column takes what the others leave. If `picks` is true, ENTER opens a picker
/// there, and each value is followed by a mark.
pub struct TableColumn<'a> {
    pub heading: &'a str,
    pub width: Option<usize>,
    pub align: Align,
    pub picks: bool,
}

impl<'a> TableColumn<'a> {
    /// Makes the column wide enough for every value it can show, so that it does not change size as
    /// values change (SP6 in UX_DRAWING.md).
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

pub fn widths(columns: &[TableColumn<'_>]) -> Vec<usize> {
    columns
        .iter()
        .map(|column| column.width.unwrap_or(0))
        .collect()
}

pub fn picker_suffix() -> String {
    format!("{SPACE}{}", marks::MSG_PICKER_MARK)
}

pub struct TableCell {
    pub text: String,
    pub style: &'static str,
}

pub struct TableRow {
    pub lead: String,
    pub lead_style: &'static str,
    pub cells: Vec<TableCell>,
}

/// The cursor is on a whole row or on one cell. When it is on a cell, every cell leaves space for
/// the mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableCursor {
    Row(Option<usize>),
    Cell(Option<(usize, usize)>),
}

pub struct Table<'a> {
    pub columns: &'a [TableColumn<'a>],
    pub rows: Vec<TableRow>,
    pub cursor: TableCursor,
}

impl Table<'_> {
    pub fn lines(&self, width: usize) -> Vec<Text> {
        (0..self.rows.len())
            .map(|row| self.row_line(row, width))
            .collect()
    }

    pub fn heading_line(&self, width: usize) -> Text {
        let mark_space = SPACE.repeat(mark_width());
        let lead = self.rows.first().map_or(0, |row| cell_width(&row.lead));
        let mut line = Text::default();
        line.append(&SPACE.repeat(lead + mark_space.len()), Style::PLAIN);
        let mut headings = String::new();
        let last = self.columns.len().saturating_sub(1);
        for (column_index, column) in self.columns.iter().enumerate() {
            if matches!(self.cursor, TableCursor::Cell(_)) && column_index > 0 {
                headings.push_str(&mark_space);
            }
            if column_index == last {
                headings.push_str(column.heading);
            } else {
                headings.push_str(&fit(
                    column.heading,
                    self.column_width(column_index, width, lead),
                ));
            }
        }
        line.append(&headings, Style::DIM);
        line
    }

    fn column_width(&self, column_index: usize, width: usize, lead: usize) -> usize {
        let column = &self.columns[column_index];
        if let Some(own_width) = column.width {
            return own_width;
        }
        let mark = mark_width();
        let marks = match self.cursor {
            TableCursor::Row(_) => mark,
            TableCursor::Cell(_) => mark * self.columns.len(),
        };
        let fixed: usize = self.columns.iter().filter_map(|other| other.width).sum();
        width.saturating_sub(lead + marks + fixed)
    }

    fn has_cursor(&self, row: usize, column: Option<usize>) -> bool {
        match (self.cursor, column) {
            (TableCursor::Row(cursor), None) => cursor == Some(row),
            (TableCursor::Cell(cursor), Some(column)) => cursor == Some((row, column)),
            _ => false,
        }
    }

    fn row_line(&self, row: usize, width: usize) -> Text {
        let shown = &self.rows[row];
        let lead = cell_width(&shown.lead);
        let mut line = Text::default();
        if let TableCursor::Row(_) = self.cursor {
            line.append_text(&cursor_text(self.has_cursor(row, None)));
        }
        line.append(&shown.lead, shown.lead_style);
        for (column_index, cell) in shown.cells.iter().enumerate() {
            if let TableCursor::Cell(_) = self.cursor {
                line.append_text(&cursor_text(self.has_cursor(row, Some(column_index))));
            }
            let room = self.column_width(column_index, width, lead);
            line.append_text(&self.cell_text(cell, room, column_index));
        }
        line
    }

    fn cell_text(&self, cell: &TableCell, room: usize, column_index: usize) -> Text {
        let picks = self.columns[column_index].picks;
        let value_room = if picks {
            room.saturating_sub(cell_width(marks::MSG_PICKER_MARK))
        } else {
            room
        };
        // Starts with empty text so that the mark does not take the value's style.
        let mut text = Text::default();
        let align = self.columns[column_index].align;
        text.append(&fit_aligned(&cell.text, value_room, align), cell.style);
        if picks {
            text.append(marks::MSG_PICKER_MARK, Style::DIM);
        }
        text
    }
}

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
