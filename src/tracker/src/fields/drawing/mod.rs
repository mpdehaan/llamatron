// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a settings page's rows are drawn. Each kind of row has a look of its own, in a file of its own: a setting as its
//! label and value on one line, a button boxed, a section's heading, a row of cells, a table's row, the Draws strip and
//! the row of tabs. A look draws its row and tells the page what it needs to place the cursor and space the rows, so
//! that nothing asks a row which kind it is. The tab box that holds rows is a widget of its own.

pub(crate) mod button;
pub(crate) mod cells;
pub(crate) mod heading;
pub(crate) mod setting;
pub(crate) mod strip;
pub(crate) mod tab_row;
pub(crate) mod table_row;

use std::fmt::Debug;

use crate::fields::field::Field;
use crate::ui::drawing::{Style, SPACE};
use crate::ui::text::Text;

/// The space between a table's cells, and after its rows' labels: its cells carry no padding of their own, so that a
/// table of five pickers, such as the Mod Matrix's lanes, fits a box at 80 columns.
pub(crate) const TABLE_CELL_GAP: &str = SPACE;

/// What drawing a field asks of its page: the cell the cursor is on in a row of cells, and whether a heading is open.
pub struct Looks<'a> {
    pub cell: usize,
    pub open: &'a dyn Fn(&Field) -> bool,
}

/// Where a field is drawn: whether the cursor is on it, how wide its label column is, and how wide it may be.
#[derive(Clone, Copy)]
pub struct FieldPlace {
    pub here: bool,
    pub label_width: usize,
    pub width: usize,
}

/// How one kind of row is drawn, and what its page needs to know of it to place the cursor and to space the rows.
pub(crate) trait RowLook: Debug {
    /// The lines the row is drawn as in its place.
    fn lines(&self, row: &Field, looks: &Looks<'_>, place: FieldPlace) -> Vec<Text>;

    /// Which of the lines the row draws holds the cursor.
    fn cursor_line(&self) -> usize {
        0
    }

    /// Whether a blank line may follow the row.
    fn may_leave_a_gap(&self) -> bool {
        true
    }

    /// Whether the row is cells side by side, even where it holds none.
    fn is_cells(&self) -> bool {
        false
    }

    /// Whether the row is a row of a table of settings.
    fn is_table_row(&self) -> bool {
        false
    }

    /// Whether the row is the row of tabs.
    fn is_tab_row(&self) -> bool {
        false
    }
}

/// The lines a field is drawn as in its place.
pub fn field_lines(field: &Field, looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
    field.look.lines(field, looks, place)
}

/// A text with spaces after it up to a width.
pub(crate) fn ljust(text: &str, width: usize) -> String {
    format!("{text:<width$}")
}

/// The cell of a row the cursor is on, the row's last where the page's cell is past its end; none where the cursor is
/// on another row.
pub(crate) fn cell_under_cursor(row: &Field, looks: &Looks<'_>, here: bool) -> Option<usize> {
    let last = row.cells.len().saturating_sub(1);
    here.then_some(looks.cell.min(last))
}

/// How a cell's value is drawn: reversed under the cursor.
pub(crate) fn cell_style(under_cursor: bool) -> &'static str {
    if under_cursor {
        Style::REVERSE
    } else {
        Style::PLAIN
    }
}

/// How a row's label is drawn: bold where the cursor is on the row.
pub(crate) fn label_style(here: bool) -> &'static str {
    if here {
        Style::BOLD
    } else {
        Style::PLAIN
    }
}
