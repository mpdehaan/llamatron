// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves a list page's cursor and runs its search (LS4 in UX.md).

use crate::keybindings::{KeyClass, ListCursor as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::widgets::panels::picker::complete_search;
use crate::widgets::PressOutcome;

/// `count` can be one more than the number of names, for the + row.
#[derive(Clone, Copy)]
pub struct ListRows<'a> {
    pub names: &'a [String],
    pub count: usize,
}

#[derive(Default)]
pub struct ListCursor {
    row: usize,
    is_searching: bool,
    typed: String,
    row_before_search: usize,
}

impl ListCursor {
    pub fn row(&self) -> usize {
        self.row
    }

    pub fn set_row(&mut self, row: usize) {
        self.row = row;
    }

    pub fn clamp_to_count(&mut self, count: usize) -> usize {
        let row = self.row.min(count.saturating_sub(1));
        self.row = row;
        row
    }

    pub fn is_searching(&self) -> bool {
        self.is_searching
    }

    pub fn typed(&self) -> &str {
        &self.typed
    }

    pub fn matches(&self, rows: ListRows<'_>) -> Vec<usize> {
        if !self.is_searching {
            return (0..rows.count).collect();
        }
        let wanted = self.typed.to_lowercase();
        rows.names
            .iter()
            .enumerate()
            .filter(|(_, name)| name.to_lowercase().contains(&wanted))
            .map(|(row, _)| row)
            .collect()
    }

    pub fn keys(&self, class: &'static KeyClass) -> Vec<KeyItem> {
        let of = |binding| KeyItem::of(class, binding);
        if !self.is_searching {
            return vec![of(&Keys::MOVE)];
        }
        vec![
            of(&Keys::CANCEL),
            of(&Keys::MOVE),
            of(&Keys::TYPE),
            of(&Keys::ERASE),
            of(&Keys::COMPLETE),
            of(&Keys::KEEP),
        ]
    }

    pub fn press(&mut self, item: &KeyItem, key: &str, rows: ListRows<'_>) -> PressOutcome {
        if item.is(&Keys::MOVE) {
            self.move_cursor(key, rows);
        } else if item.is(&Keys::START) {
            self.is_searching = true;
            self.typed.clear();
            self.row_before_search = self.row;
        } else if item.is(&Keys::CANCEL) && self.is_searching {
            self.is_searching = false;
            self.row = self.row_before_search;
            self.clamp_to_count(rows.count);
        } else if item.is(&Keys::KEEP) && self.is_searching {
            self.is_searching = false;
        } else if item.is(&Keys::ERASE) && self.is_searching {
            self.typed.pop();
            self.move_cursor_to_match(rows);
        } else if item.is(&Keys::COMPLETE) && self.is_searching {
            self.complete(rows);
        } else {
            return PressOutcome::NotHandled;
        }
        PressOutcome::Changed
    }

    pub fn type_character(&mut self, character: char, rows: ListRows<'_>) {
        self.typed.push(character);
        self.move_cursor_to_match(rows);
    }

    fn move_cursor(&mut self, key: &str, rows: ListRows<'_>) {
        let matches = self.matches(rows);
        let Some(first) = matches.first() else {
            return;
        };
        let row = self.row;
        match matches.iter().position(|matching_row| *matching_row == row) {
            None => self.row = *first,
            Some(index) => self.row = matches[stepped_place(index, matches.len(), arrow_step(key))],
        }
    }

    fn complete(&mut self, rows: ListRows<'_>) {
        let found: Vec<String> = self
            .matches(rows)
            .iter()
            .filter_map(|row| rows.names.get(*row).cloned())
            .collect();
        self.typed = complete_search(&found, &self.typed);
        self.move_cursor_to_match(rows);
    }

    fn move_cursor_to_match(&mut self, rows: ListRows<'_>) {
        let matches = self.matches(rows);
        if !matches.is_empty() && !matches.contains(&self.row) {
            self.row = matches[0];
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_names::keys;

    use super::*;
    use crate::keybindings::ListPage as PageKeys;

    fn names() -> Vec<String> {
        let (bass, bassline, drums, lead) = ("bass", "bassline", "drums", "lead");
        [bass, bassline, drums, lead]
            .iter()
            .map(|name| name.to_string())
            .collect()
    }

    fn press(list: &mut ListCursor, binding: &'static crate::keybindings::Binding, key: &str) {
        let names = names();
        let rows = ListRows {
            names: &names,
            count: names.len() + 1,
        };
        list.press(&KeyItem::of(&PageKeys::CLASS, binding), key, rows);
    }

    #[test]
    fn a_search_keeps_its_rows_and_esc_puts_the_cursor_back() {
        let (drums, bass, bassline) = (2, 0, 1);
        let names = names();
        let rows = ListRows {
            names: &names,
            count: names.len() + 1,
        };
        let mut list = ListCursor::default();
        list.set_row(drums);
        press(&mut list, &Keys::START, keys::SLASH);
        assert!(list.is_searching());
        let typed = 'b';
        list.type_character(typed, rows);
        assert_eq!(list.matches(rows), [bass, bassline]);
        assert_eq!(list.row(), bass);
        press(&mut list, &Keys::COMPLETE, keys::TAB);
        assert_eq!(list.typed(), names[bass]);
        press(&mut list, &Keys::MOVE, keys::DOWN);
        assert_eq!(list.row(), bassline);
        press(&mut list, &Keys::MOVE, keys::DOWN);
        assert_eq!(list.row(), bassline, "the last row kept stops the cursor");
        press(&mut list, &Keys::CANCEL, keys::ESCAPE);
        assert!(!list.is_searching());
        assert_eq!(list.row(), drums);
    }
}
