// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker: a list of choices in a dialog, as many as it shows centered on the cursor, each row the cursor's mark and
//! its text fitted to the dialog, and what is typed to search shown over them.

use llamatron_names::{fill, keys};
use llamatron_strings::{marks, named};

use crate::keybindings::Picker as PickerKeys;
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place};
use crate::screen::drawing::{fit, marked_row, Style, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::viewport::Window;
use crate::widgets::{Pressed, Widget};

/// One row of a picker: its text, and the style it is drawn in, dim for a heading that is never chosen.
pub struct PickerRow {
    pub text: String,
    pub style: &'static str,
}

impl PickerRow {
    /// A row drawn plain.
    pub fn plain(text: String) -> PickerRow {
        PickerRow {
            text,
            style: Style::PLAIN,
        }
    }
}

/// A picker's rows, the row the cursor is on, and how many rows it shows.
pub struct Picker {
    pub rows: Vec<PickerRow>,
    pub cursor: usize,
    pub room: usize,
}

impl Picker {
    /// The rows shown around the cursor, each fitted to a width.
    pub fn lines(&self, width: usize) -> Vec<Text> {
        let shown = Window::centered_on(self.rows.len(), self.cursor, self.room);
        shown.map(|place| self.line(place, width)).collect()
    }

    /// One row's line: the cursor's mark and its text, fitted to a width.
    fn line(&self, place: usize, width: usize) -> Text {
        let row = &self.rows[place];
        marked_row(place == self.cursor, &row.text, width, row.style)
    }
}

/// How many choices a picker shows at once.
const SHOWN_CHOICES: usize = 12;

/// What was typed completed as far as every label found agrees, ignoring case.
pub(crate) fn completed_from(labels: &[String], typed: &str) -> String {
    let lowered = typed.to_lowercase();
    let all_start_with = |start: &str| {
        labels
            .iter()
            .all(|label| label.to_lowercase().starts_with(start))
    };
    if labels.is_empty() || !all_start_with(&lowered) {
        return typed.to_string();
    }
    let first: Vec<char> = labels[0].chars().collect();
    let mut length = cell_width(typed);
    while length < first.len() {
        let longer: String = first[..length + 1]
            .iter()
            .collect::<String>()
            .to_lowercase();
        if !all_start_with(&longer) {
            break;
        }
        length += 1;
    }
    first[..length].iter().collect()
}

/// A list of choices to pick one from, the widget every picker dialog holds: the choices, the places of headings among
/// them that are never chosen, the choice the cursor is on, and what is typed to search them. It answers the picker's
/// keys itself, so that every picker moves, searches and chooses alike.
pub struct ChoiceList {
    pub options: Vec<String>,
    pub headings: Vec<usize>,
    pub current: usize,
    pub typed: String,
}

impl ChoiceList {
    /// A list of choices opened on one.
    pub fn new(options: Vec<String>, current: usize) -> ChoiceList {
        let current = current.min(options.len().saturating_sub(1));
        ChoiceList {
            options,
            headings: Vec::new(),
            current,
            typed: String::new(),
        }
    }

    /// The places of the choices the search matches, the headings left out.
    pub fn matches(&self) -> Vec<usize> {
        let wanted = self.typed.to_lowercase();
        (0..self.options.len())
            .filter(|place| {
                self.options[*place].to_lowercase().contains(&wanted)
                    && !self.headings.contains(place)
            })
            .collect()
    }

    /// The places the list shows: the matches while searching, and every choice with its headings otherwise.
    fn shown_places(&self) -> Vec<usize> {
        if !self.typed.is_empty() || self.headings.is_empty() {
            return self.matches();
        }
        (0..self.options.len()).collect()
    }

    /// Whether the cursor is on a choice the search keeps, which ENTER chooses.
    pub fn can_choose(&self) -> bool {
        self.matches().contains(&self.current)
    }

    /// Up or Down among the choices the search keeps, the first where the cursor is on none.
    fn move_cursor(&mut self, key: &str) {
        let matches = self.matches();
        if matches.is_empty() {
            return;
        }
        match matches.iter().position(|place| *place == self.current) {
            None => self.current = matches[0],
            Some(place) => {
                let moved = stepped_place(place, matches.len(), arrow_step(key));
                self.current = matches[moved];
            }
        }
    }

    /// A character typed into the search, Space as a space.
    pub fn type_key(&mut self, key: &str) {
        let character = if key == keys::SPACE { SPACE } else { key };
        self.typed.push_str(character);
        self.move_cursor_to_match();
    }

    /// Keep the cursor on a match, the first where it is on none.
    fn move_cursor_to_match(&mut self) {
        let matches = self.matches();
        if !matches.is_empty() && !matches.contains(&self.current) {
            self.current = matches[0];
        }
    }

    /// The search completed as far as every match agrees.
    fn completed(&self) -> String {
        let names: Vec<String> = self
            .matches()
            .iter()
            .map(|place| self.options[*place].clone())
            .collect();
        completed_from(&names, &self.typed)
    }

    /// The list's lines: what is typed while searching, then the choices around the cursor.
    pub fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines: Vec<Text> = search_line(&self.typed, width).into_iter().collect();
        let shown = self.shown_places();
        let at = if self.can_choose() {
            shown
                .iter()
                .position(|place| *place == self.current)
                .unwrap_or(0)
        } else {
            0
        };
        let rows = shown.iter().map(|place| self.picker_row(*place)).collect();
        let picker = Picker {
            rows,
            cursor: at,
            room: SHOWN_CHOICES,
        };
        lines.extend(picker.lines(width));
        lines
    }

    /// A choice's row, a heading among them dim, since it is never chosen.
    fn picker_row(&self, place: usize) -> PickerRow {
        let style = if self.headings.contains(&place) {
            Style::DIM
        } else {
            Style::PLAIN
        };
        PickerRow {
            text: self.options[place].clone(),
            style,
        }
    }
}

impl Widget for ChoiceList {
    fn measure(&self, width: usize) -> Size {
        let lines = self.lines(width);
        Size {
            width: lines.iter().map(Text::cell_len).max().unwrap_or(0),
            height: lines.len(),
        }
    }

    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines(width)
    }

    /// The keys the list answers, erasing and completing only while something is typed.
    fn keys(&self) -> Vec<KeyItem> {
        let bind = |binding| KeyItem::of(&PickerKeys::CLASS, binding);
        let mut keys = vec![
            bind(&PickerKeys::MOVE),
            bind(&PickerKeys::CHOOSE),
            bind(&PickerKeys::SEARCH),
        ];
        if !self.typed.is_empty() {
            keys.push(bind(&PickerKeys::ERASE));
            keys.push(bind(&PickerKeys::COMPLETE));
        }
        keys
    }

    /// What a key does to the list: moves its cursor, types, erases or completes the search, or chooses the choice the
    /// cursor is on; a key it does not answer passes to the dialog holding it.
    fn press(&mut self, item: &KeyItem, key: &str) -> Pressed {
        if item.is(&PickerKeys::MOVE) {
            self.move_cursor(key);
        } else if item.is(&PickerKeys::CHOOSE) {
            return if self.can_choose() {
                Pressed::Chose(self.current)
            } else {
                Pressed::Moved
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
            return Pressed::Passed;
        }
        Pressed::Moved
    }
}

/// What is typed to search a picker, dim over its rows, or nothing while nothing is typed.
pub fn search_line(typed: &str, width: usize) -> Option<Text> {
    if typed.is_empty() {
        return None;
    }
    let shown = named(marks::MSG_SEARCH_SHOWN, &[(fill::TEXT, typed.into())]);
    Some(Text::styled(
        &fit(&format!("{SPACE}{shown}"), width),
        Style::DIM,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keybindings::Dialog;
    use crate::screen::drawing::cursor_mark;
    use crate::screen::text::cell_width;

    #[test]
    fn a_picker_shows_its_room_of_rows_around_the_cursor_fitted_to_its_width() {
        let count = 20;
        let room = 5;
        let cursor = 10;
        let width = 12;
        let rows = (0..count)
            .map(|place| PickerRow::plain(format!("choice number {place}")))
            .collect();
        let picker = Picker { rows, cursor, room };
        let lines = picker.lines(width);
        assert_eq!(lines.len(), room);
        assert!(lines.iter().all(|line| cell_width(&line.text()) <= width));
        let here = true;
        let marked: Vec<&Text> = lines
            .iter()
            .filter(|line| line.text().starts_with(cursor_mark(here)))
            .collect();
        assert_eq!(marked.len(), 1);
        assert!(search_line("", width).is_none());
        let typed = "ba";
        assert!(search_line(typed, width).is_some_and(|line| line.text().contains(typed)));
    }

    #[test]
    fn a_choice_list_moves_searches_and_chooses_by_its_own_keys() {
        let names = ["bass", "drums", "keys"];
        let options = names.iter().map(|name| name.to_string()).collect();
        let mut list = ChoiceList::new(options, 0);
        let moving = KeyItem::of(&PickerKeys::CLASS, &PickerKeys::MOVE);
        let choosing = KeyItem::of(&PickerKeys::CLASS, &PickerKeys::CHOOSE);
        let searching = KeyItem::of(&PickerKeys::CLASS, &PickerKeys::SEARCH);
        let second = 1;
        let third = 2;
        assert_eq!(list.press(&moving, keys::DOWN), Pressed::Moved);
        assert_eq!(list.press(&choosing, keys::ENTER), Pressed::Chose(second));
        let letter = "k";
        list.press(&searching, letter);
        assert_eq!(list.matches(), [third]);
        assert_eq!(list.press(&choosing, keys::ENTER), Pressed::Chose(third));
        let unanswered = KeyItem::of(&PickerKeys::CLASS, &Dialog::CANCEL);
        assert_eq!(list.press(&unanswered, keys::ESCAPE), Pressed::Passed);
    }
}
