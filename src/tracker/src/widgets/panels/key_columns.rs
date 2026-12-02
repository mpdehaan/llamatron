// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The help's columns of keys: every key a cell, its label in reverse video and what it does, filled down one column
//! and then the next, each column an equal share of the width.

use crate::keys::shown::KeyItem;
use crate::screen::drawing::SPACE;
use crate::screen::text::Text;
use crate::widgets::theme::{style_of, Role};

/// Keys laid out in so many columns.
pub struct KeyColumns<'a> {
    pub keys: &'a [KeyItem],
    pub columns: usize,
}

impl KeyColumns<'_> {
    /// The keys as lines across a width, filled down one column and then the next.
    pub fn lines(&self, width: usize) -> Vec<Text> {
        let rows = self.keys.len().div_ceil(self.columns);
        let column_width = width / self.columns;
        (0..rows)
            .map(|row| self.row_line(row, rows, column_width))
            .collect()
    }

    /// One line of the columns: the key of each column on this row, where the column holds one.
    fn row_line(&self, row: usize, rows: usize, column_width: usize) -> Text {
        let mut line = Text::default();
        for column in 0..self.columns {
            if let Some(item) = self.keys.get(row + column * rows) {
                line.append_text(&key_cell(item, column_width));
            }
        }
        line
    }
}

/// One key as a cell of a width: its label in reverse video, then what it does, cut and padded to the width.
fn key_cell(item: &KeyItem, width: usize) -> Text {
    let mut cell = Text::default();
    cell.append(
        &format!("{SPACE}{}{SPACE}", item.label),
        style_of(Role::Key),
    );
    cell.append(&format!("{SPACE}{}", item.what), style_of(Role::Plain));
    let mut cell = cell.slice(0, width.min(cell.cell_len()));
    let room = width.saturating_sub(cell.cell_len());
    cell.append(&SPACE.repeat(room), style_of(Role::Plain));
    cell
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keybindings::HelpDialog as HelpKeys;
    use crate::screen::text::cell_width;

    #[test]
    fn keys_fill_down_each_column_within_its_share_of_the_width() {
        let key = KeyItem::of(&HelpKeys::CLASS, &HelpKeys::CLOSE);
        let count = 5;
        let columns = 2;
        let width = 40;
        let keys = vec![key; count];
        let lines = KeyColumns {
            keys: &keys,
            columns,
        }
        .lines(width);
        let rows = 3;
        assert_eq!(lines.len(), rows);
        assert!(lines.iter().all(|line| cell_width(&line.text()) <= width));
    }
}
