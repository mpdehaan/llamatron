// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the help dialog's keys in columns.

use llamatron_session::drawing::theme::{style_of, TextRole};
use llamatron_session::drawing::SPACE;

use crate::keys::shown::KeyItem;
use crate::prelude::*;

pub(crate) struct KeyColumns<'a> {
    pub(crate) keys: &'a [KeyItem],
    pub(crate) columns: usize,
}

impl KeyColumns<'_> {
    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        let rows = self.keys.len().div_ceil(self.columns);
        let column_width = width / self.columns;
        (0..rows).map(|row| self.row_line(row, rows, column_width)).collect()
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
    cell.append(&format!("{SPACE}{}{SPACE}", item.label), style_of(TextRole::Key));
    cell.append(&format!("{SPACE}{}", item.what), style_of(TextRole::Plain));
    let mut cell = cell.slice(0, width.min(cell.cell_len()));
    let padding = width.saturating_sub(cell.cell_len());
    cell.append(&SPACE.repeat(padding), style_of(TextRole::Plain));
    cell
}

#[cfg(test)]
mod tests {
    use llamatron_session::drawing::text::cell_width;

    use super::*;
    use crate::keybindings::HelpDialog as HelpKeys;

    #[test]
    fn keys_fill_down_each_column_within_its_share_of_the_width() {
        let key = KeyItem::of(&HelpKeys::CLASS, &HelpKeys::CLOSE);
        let count = 5;
        let columns = 2;
        let width = 40;
        let keys = vec![key; count];
        let lines = KeyColumns { keys: &keys, columns }.lines(width);
        let rows = 3;
        assert_eq!(lines.len(), rows);
        assert!(lines.iter().all(|line| cell_width(&line.text()) <= width));
    }
}
