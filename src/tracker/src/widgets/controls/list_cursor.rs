// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list cursor widget: the row a list's cursor is on, moved by Up and Down over the rows a search keeps, and the
//! search itself (`UX.md`'s `LS4`): `/` starts it from the cursor's row, typing keeps the rows holding what is typed,
//! Bksp erases, Tab completes as far as every row kept agrees, ENTER keeps the cursor and shows every row again, and
//! ESC puts the cursor back where the search started. Every list page answers these keys through it.

use std::cell::Cell;

use crate::keybindings::{KeyClass, ListCursor as Keys};
use crate::ui::keys::KeyItem;
use crate::ui::stepping::{arrow_step, stepped_place};
use crate::widgets::panels::picker::completed_from;
use crate::widgets::Pressed;

/// The rows a list's cursor moves over: each row's name, as the search reads it, and how many rows there are, a + row
/// after the named ones counted where the list adds.
#[derive(Clone, Copy)]
pub struct ListRows<'a> {
    pub names: &'a [String],
    pub count: usize,
}

/// A list's cursor and its search: the row the cursor is on, and while searching what is typed and where the search
/// started. The cursor is kept where drawing may bring it back within the rows.
#[derive(Default)]
pub struct ListCursor {
    place: Cell<usize>,
    searching: bool,
    typed: String,
    before_search: usize,
}

impl ListCursor {
    /// The row the cursor is on.
    pub fn place(&self) -> usize {
        self.place.get()
    }

    /// Put the cursor on a row.
    pub fn set_place(&self, place: usize) {
        self.place.set(place);
    }

    /// The cursor's row, brought back within so many rows where it fell past them.
    pub fn kept_within(&self, count: usize) -> usize {
        let place = self.place.get().min(count.saturating_sub(1));
        self.place.set(place);
        place
    }

    pub fn is_searching(&self) -> bool {
        self.searching
    }

    /// What the search has typed.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// The places of the rows a search keeps, those whose names hold what is typed whatever its case; every place, the +
    /// row's among them, when not searching.
    pub fn matches(&self, rows: ListRows<'_>) -> Vec<usize> {
        if !self.searching {
            return (0..rows.count).collect();
        }
        let wanted = self.typed.to_lowercase();
        rows.names
            .iter()
            .enumerate()
            .filter(|(_, name)| name.to_lowercase().contains(&wanted))
            .map(|(place, _)| place)
            .collect()
    }

    /// The keys the cursor answers, bound under the page's class: while searching, ESC, the arrows, typing, Bksp, Tab
    /// and ENTER; otherwise the arrows.
    pub fn keys(&self, class: &'static KeyClass) -> Vec<KeyItem> {
        let of = |binding| KeyItem::of(class, binding);
        if !self.searching {
            return vec![of(&Keys::MOVE).wanting_key()];
        }
        vec![
            of(&Keys::CANCEL),
            of(&Keys::MOVE).wanting_key(),
            of(&Keys::TYPE).wanting_key(),
            of(&Keys::ERASE),
            of(&Keys::COMPLETE),
            of(&Keys::KEEP),
        ]
    }

    /// What a key does to the cursor or the search over some rows; Passed for a key of the page's own.
    pub fn press(&mut self, item: &KeyItem, key: &str, rows: ListRows<'_>) -> Pressed {
        if item.is(&Keys::MOVE) {
            self.move_over(key, rows);
        } else if item.is(&Keys::START) {
            self.searching = true;
            self.typed.clear();
            self.before_search = self.place.get();
        } else if item.is(&Keys::CANCEL) && self.searching {
            self.searching = false;
            self.place.set(self.before_search);
            self.kept_within(rows.count);
        } else if item.is(&Keys::KEEP) && self.searching {
            self.searching = false;
        } else if item.is(&Keys::ERASE) && self.searching {
            self.typed.pop();
            self.settle(rows);
        } else if item.is(&Keys::COMPLETE) && self.searching {
            self.complete(rows);
        } else {
            return Pressed::Passed;
        }
        Pressed::Moved
    }

    /// A character typed into the search, the cursor going to the first row kept where its own is not.
    pub fn type_character(&mut self, character: char, rows: ListRows<'_>) {
        self.typed.push(character);
        self.settle(rows);
    }

    /// Up or Down over the rows a search keeps, stopping at either end.
    fn move_over(&self, key: &str, rows: ListRows<'_>) {
        let places = self.matches(rows);
        let Some(first) = places.first() else {
            return;
        };
        let place = self.place.get();
        match places.iter().position(|each| *each == place) {
            None => self.place.set(*first),
            Some(at) => self
                .place
                .set(places[stepped_place(at, places.len(), arrow_step(key))]),
        }
    }

    /// What is typed grows as far as every row the search keeps agrees from its start, as a shell completes.
    fn complete(&mut self, rows: ListRows<'_>) {
        let found: Vec<String> = self
            .matches(rows)
            .iter()
            .filter_map(|place| rows.names.get(*place).cloned())
            .collect();
        self.typed = completed_from(&found, &self.typed);
        self.settle(rows);
    }

    /// The cursor onto the first row the search keeps, where the row it is on is not kept.
    fn settle(&self, rows: ListRows<'_>) {
        let places = self.matches(rows);
        if !places.is_empty() && !places.contains(&self.place.get()) {
            self.place.set(places[0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_names::keys;

    use super::*;
    use crate::keybindings::ListPage as PageKeys;

    /// The made-up names of a list's rows, the + row after them.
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

    /// A search from drums keeps the rows holding what is typed, Tab completes what they share, Down moves over the
    /// rows kept alone, and ESC puts the cursor back on drums.
    #[test]
    fn a_search_keeps_its_rows_and_esc_puts_the_cursor_back() {
        let (drums, bass, bassline) = (2, 0, 1);
        let names = names();
        let rows = ListRows {
            names: &names,
            count: names.len() + 1,
        };
        let mut list = ListCursor::default();
        list.set_place(drums);
        press(&mut list, &Keys::START, keys::SLASH);
        assert!(list.is_searching());
        let typed = 'b';
        list.type_character(typed, rows);
        assert_eq!(list.matches(rows), [bass, bassline]);
        assert_eq!(list.place(), bass);
        press(&mut list, &Keys::COMPLETE, keys::TAB);
        assert_eq!(list.typed(), names[bass]);
        press(&mut list, &Keys::MOVE, keys::DOWN);
        assert_eq!(list.place(), bassline);
        press(&mut list, &Keys::MOVE, keys::DOWN);
        assert_eq!(list.place(), bassline, "the last row kept stops the cursor");
        press(&mut list, &Keys::CANCEL, keys::ESCAPE);
        assert!(!list.is_searching());
        assert_eq!(list.place(), drums);
    }
}
