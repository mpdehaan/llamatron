// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the help dialog's keys in columns.

use crate::keys::shown::KeyItem;
use crate::screen::drawing::SPACE;
use crate::screen::text::Text;
use crate::widgets::theme::{style_of, Role};

pub struct KeyColumns<'a> {
    pub keys: &'a [KeyItem],
    pub columns: usize,
}

impl KeyColumns<'_> {
    pub fn lines(&self, width: usize) -> Vec<Text> {
        let rows = self.keys.len().div_ceil(self.columns);
        let column_width = width / self.columns;
        (0..rows)
            .map(|row| self.row_line(row, rows, column_width))
            .collect()
    }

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

fn key_cell(item: &KeyItem, width: usize) -> Text {
    let mut cell = Text::default();
    cell.append(
        &format!("{SPACE}{}{SPACE}", item.label),
        style_of(Role::Key),
    );
    cell.append(&format!("{SPACE}{}", item.what), style_of(Role::Plain));
    let mut cell = cell.slice(0, width.min(cell.cell_len()));
    let padding = width.saturating_sub(cell.cell_len());
    cell.append(&SPACE.repeat(padding), style_of(Role::Plain));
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
