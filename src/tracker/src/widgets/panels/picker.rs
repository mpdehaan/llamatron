// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of choices to pick from, with a search.

use crate::keybindings::Picker as PickerKeys;
use crate::keys::constants::keys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::prelude::*;
use crate::screen::drawing::{fit, marked_row, Styles, SPACE};
use crate::screen::text::cell_width;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::viewport::center_item;
use crate::widgets::{PressOutcome, Widget};

pub(crate) struct PickerRow {
    pub(crate) text: String,
    pub(crate) style: &'static str,
}

impl PickerRow {
    pub(crate) fn plain(text: String) -> PickerRow {
        PickerRow { text, style: Styles::PLAIN }
    }
}

pub(crate) struct Picker {
    pub(crate) rows: Vec<PickerRow>,
    pub(crate) cursor: usize,
    pub(crate) visible_count: usize,
}

impl Picker {
    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        let shown = center_item(self.rows.len(), self.cursor, self.visible_count);
        shown.map(|index| self.line(index, width)).collect()
    }

    fn line(&self, index: usize, width: usize) -> Text {
        let row = &self.rows[index];
        marked_row(index == self.cursor, &row.text, width, row.style)
    }
}

const VISIBLE_CHOICES: usize = 12;

pub(crate) fn complete_search(labels: &[String], typed: &str) -> String {
    let lowered = typed.to_lowercase();
    let all_start_with =
        |start: &str| labels.iter().all(|label| label.to_lowercase().starts_with(start));
    if labels.is_empty() || !all_start_with(&lowered) {
        return typed.to_string();
    }
    let first: Vec<char> = labels[0].chars().collect();
    let mut length = cell_width(typed);
    while length < first.len() {
        let longer: String = first[..length + 1].iter().collect::<String>().to_lowercase();
        if !all_start_with(&longer) {
            break;
        }
        length += 1;
    }
    first[..length].iter().collect()
}

/// The options at the indexes `unavailable` are dim, and the cursor passes over them.
pub(crate) struct PickerList {
    pub(crate) options: Vec<String>,
    pub(crate) unavailable: Vec<usize>,
    pub(crate) current: usize,
    pub(crate) typed: String,
}

impl PickerList {
    pub(crate) fn new(options: Vec<String>, current: usize) -> PickerList {
        let current = current.min(options.len().saturating_sub(1));
        PickerList { options, unavailable: Vec::new(), current, typed: String::new() }
    }

    pub(crate) fn matches(&self) -> Vec<usize> {
        let wanted = self.typed.to_lowercase();
        (0..self.options.len())
            .filter(|index| {
                self.options[*index].to_lowercase().contains(&wanted)
                    && !self.unavailable.contains(index)
            })
            .collect()
    }

    fn visible_options(&self) -> Vec<usize> {
        if !self.typed.is_empty() || self.unavailable.is_empty() {
            return self.matches();
        }
        (0..self.options.len()).collect()
    }

    pub(crate) fn can_choose(&self) -> bool {
        self.matches().contains(&self.current)
    }

    fn move_cursor(&mut self, key: &str) {
        let matches = self.matches();
        if matches.is_empty() {
            return;
        }
        match matches.iter().position(|index| *index == self.current) {
            None => self.current = matches[0],
            Some(index) => {
                let moved = stepped_place(index, matches.len(), arrow_step(key));
                self.current = matches[moved];
            }
        }
    }

    pub(crate) fn type_key(&mut self, key: &str) {
        let character = if key == keys::SPACE { SPACE } else { key };
        self.typed.push_str(character);
        self.move_cursor_to_match();
    }

    fn move_cursor_to_match(&mut self) {
        let matches = self.matches();
        if !matches.is_empty() && !matches.contains(&self.current) {
            self.current = matches[0];
        }
    }

    fn completed(&self) -> String {
        let names: Vec<String> =
            self.matches().iter().map(|index| self.options[*index].clone()).collect();
        complete_search(&names, &self.typed)
    }

    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines: Vec<Text> = search_line(&self.typed, width).into_iter().collect();
        let shown = self.visible_options();
        let cursor = if self.can_choose() {
            shown.iter().position(|index| *index == self.current).unwrap_or(0)
        } else {
            0
        };
        let rows = shown.iter().map(|index| self.picker_row(*index)).collect();
        let picker = Picker { rows, cursor, visible_count: VISIBLE_CHOICES };
        lines.extend(picker.lines(width));
        lines
    }

    fn picker_row(&self, index: usize) -> PickerRow {
        let style = if self.unavailable.contains(&index) { Styles::DIM } else { Styles::PLAIN };
        PickerRow { text: self.options[index].clone(), style }
    }
}

impl Widget for PickerList {
    fn measure(&self, width: usize) -> Size {
        let lines = self.lines(width);
        Size { width: lines.iter().map(Text::cell_len).max().unwrap_or(0), height: lines.len() }
    }

    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines(width)
    }

    fn keys(&self) -> Vec<KeyItem> {
        let bind = |binding| KeyItem::of(&PickerKeys::CLASS, binding);
        let mut keys =
            vec![bind(&PickerKeys::MOVE), bind(&PickerKeys::CHOOSE), bind(&PickerKeys::SEARCH)];
        if !self.typed.is_empty() {
            keys.push(bind(&PickerKeys::ERASE));
            keys.push(bind(&PickerKeys::COMPLETE));
        }
        keys
    }

    fn press(&mut self, item: &KeyItem, key: &str) -> PressOutcome {
        if item.is(&PickerKeys::MOVE) {
            self.move_cursor(key);
        } else if item.is(&PickerKeys::CHOOSE) {
            return if self.can_choose() {
                PressOutcome::Chosen(self.current)
            } else {
                PressOutcome::Changed
            };
        } else if item.is(&PickerKeys::SEARCH) {
            self.type_key(key);
        } else if item.is(&PickerKeys::ERASE) {
            self.typed.pop();
            self.move_cursor_to_match();
        } else if item.is(&PickerKeys::COMPLETE) {
            self.typed = self.completed();
            self.move_cursor_to_match();
        } else {
            return PressOutcome::NotHandled;
        }
        PressOutcome::Changed
    }
}

pub(crate) fn search_line(typed: &str, width: usize) -> Option<Text> {
    if typed.is_empty() {
        return None;
    }
    let shown = named(marks::MSG_SEARCH_SHOWN, &[(fill::TEXT, typed.into())]);
    Some(Text::styled(&fit(&format!("{SPACE}{shown}"), width), Styles::DIM))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keybindings::Dialog;
    use crate::screen::drawing::SELECTED_MARK;
    use crate::screen::text::cell_width;

    #[test]
    fn a_picker_shows_its_room_of_rows_around_the_cursor_fitted_to_its_width() {
        let count = 20;
        let visible_count = 5;
        let cursor = 10;
        let width = 12;
        let rows =
            (0..count).map(|index| PickerRow::plain(format!("choice number {index}"))).collect();
        let picker = Picker { rows, cursor, visible_count };
        let lines = picker.lines(width);
        assert_eq!(lines.len(), visible_count);
        assert!(lines.iter().all(|line| cell_width(&line.text()) <= width));
        let marked: Vec<&Text> =
            lines.iter().filter(|line| line.text().starts_with(SELECTED_MARK)).collect();
        assert_eq!(marked.len(), 1);
        assert!(search_line("", width).is_none());
        let typed = "ba";
        assert!(search_line(typed, width).is_some_and(|line| line.text().contains(typed)));
    }

    #[test]
    fn a_choice_list_moves_searches_and_chooses_by_its_own_keys() {
        let names = ["bass", "drums", "keys"];
        let options = names.iter().map(|name| name.to_string()).collect();
        let mut list = PickerList::new(options, 0);
        let moving = KeyItem::of(&PickerKeys::CLASS, &PickerKeys::MOVE);
        let choosing = KeyItem::of(&PickerKeys::CLASS, &PickerKeys::CHOOSE);
        let searching = KeyItem::of(&PickerKeys::CLASS, &PickerKeys::SEARCH);
        let second = 1;
        let third = 2;
        assert_eq!(list.press(&moving, keys::DOWN), PressOutcome::Changed);
        assert_eq!(list.press(&choosing, keys::ENTER), PressOutcome::Chosen(second));
        let letter = "k";
        list.press(&searching, letter);
        assert_eq!(list.matches(), [third]);
        assert_eq!(list.press(&choosing, keys::ENTER), PressOutcome::Chosen(third));
        let unanswered = KeyItem::of(&PickerKeys::CLASS, &Dialog::CANCEL);
        assert_eq!(list.press(&unanswered, keys::ESCAPE), PressOutcome::NotHandled);
    }
}
