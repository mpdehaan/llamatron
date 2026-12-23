// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picker open: the text typed to search it, which its list narrows to, and the keys that type it, move its cursor
//! among the choices left and choose one.

use std::ops::Range;

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_model::commands::dialog::ChoiceTab;
use llamatron_model::fields::picker::FieldPicker;

use crate::input::key::Key;
use crate::open_dialog::{shown_rows, stepped_tab};
use crate::prompts::{Dropdown, PromptState, Reply};
use crate::set_session::SetSession;

/// The fewest choices a picker lists for typing to search it: fewer are seen at a glance.
const FEWEST_SEARCHED: usize = 10;

/// The text typed to search a picker, empty until a letter is typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PickerSearch {
    text: String,
}

impl PickerSearch {
    /// The text typed.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the search finds a choice: its name holds the text typed, whatever its letters' case.
    pub fn finds(&self, name: &str) -> bool {
        name.to_lowercase().contains(&self.text)
    }

    /// A letter, digit or mark typed, or the last one taken away by Bksp; whether the key does either.
    fn press(&mut self, key: Key) -> bool {
        match key {
            Key::Character(character) => {
                self.text.push(character);
                self.text = TextLimit::ONE_LINE.fit(&self.text);
            }
            Key::Backspace => {
                self.text.pop();
            }
            _ => return false,
        }
        true
    }
}

/// The first choice found of the tab a key shows from the tab showing some rows, passing every tab that holds none.
fn stepped_to_tab(
    key: Key,
    tabs: &[ChoiceTab],
    shown: &Range<usize>,
    found: &[usize],
) -> Option<usize> {
    let first_in = |tab: &ChoiceTab| found.iter().copied().find(|row| tab.rows.contains(row));
    let firsts: Vec<usize> = tabs.iter().filter_map(first_in).collect();
    let at = firsts.iter().position(|row| shown.contains(row)).unwrap_or_default();
    firsts.get(stepped_tab(key, at, firsts.len())?).copied()
}

impl PromptState {
    /// A key that types the search, the cursor then staying on its choice where the search finds it, else going to the
    /// first found of the tab shown, else of any; whether the key types it.
    pub(crate) fn search_choices(&mut self, key: Key, choices: &FieldPicker) -> bool {
        if !self.search.press(key) {
            return false;
        }
        let (cursor, found) = (self.cursor(choices), self.found_rows(choices));
        let shown = shown_rows(self.dialog().choice_tabs(), cursor, choices.choices.len());
        let in_tab = found.iter().find(|row| shown.contains(row));
        let first = if found.contains(&cursor) { None } else { in_tab.or(found.first()) };
        if let Some(first) = first {
            self.move_cursor(*first);
        }
        true
    }

    /// A key on the choices the search finds: Up and Down move the cursor within the tab shown, stopping at either end,
    /// the tab keys show another tab that holds a choice found, the cursor on its first, and ENTER chooses the row under
    /// the cursor, where it is found.
    pub(crate) fn press_on_choices(&mut self, key: Key, choices: &FieldPicker) -> Option<Reply> {
        let (cursor, found) = (self.cursor(choices), self.found_rows(choices));
        if key == Key::Enter {
            let row = found.into_iter().find(|row| *row == cursor)?;
            return Some(Reply::Choice(choices.keys.get(row)?.clone()));
        }
        let tabs = self.dialog().choice_tabs();
        let shown = shown_rows(tabs, cursor, choices.choices.len());
        let mut in_tab = found.iter().copied().filter(|row| shown.contains(row));
        let moved = match key {
            Key::Up => in_tab.rfind(|row| *row < cursor)?,
            Key::Down => in_tab.find(|row| *row > cursor)?,
            _ => stepped_to_tab(key, tabs, &shown, &found)?,
        };
        self.move_cursor(moved);
        None
    }

    /// Show the tab at a place, the cursor on its first choice the search finds; nothing where it finds none there.
    pub(crate) fn show_choice_tab(&mut self, at: usize, choices: &FieldPicker) {
        let found = self.found_rows(choices);
        let tab = self.dialog().choice_tabs().get(at);
        let first = tab.and_then(|tab| found.into_iter().find(|row| tab.rows.contains(row)));
        if let Some(first) = first {
            self.move_cursor(first);
        }
    }

    /// The places of the choices the search finds, in their order.
    fn found_rows(&self, choices: &FieldPicker) -> Vec<usize> {
        (choices.choices.iter().enumerate())
            .filter(|(_, choice)| self.search.finds(&choice.name))
            .map(|(row, _)| row)
            .collect()
    }
}

impl SetSession {
    /// The search of the picker open, where typing searches it: in one that lists many choices, those of all its tabs
    /// counted, but the songs' dropdown, where N and Bksp rename and delete a song, and a General MIDI sound's, where L
    /// listens.
    pub fn picker_search(&self) -> Option<&PickerSearch> {
        let state = self.prompt()?;
        let has_letter_keys =
            state.dropdown() == Some(&Dropdown::Songs) || self.picked_sound_row().is_some();
        let (choices, _) = self.picker()?;
        let has_many = choices.choices.len() >= FEWEST_SEARCHED;
        (has_many && !has_letter_keys).then_some(&state.search)
    }
}
