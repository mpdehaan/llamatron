// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker: a list of choices in a dialog, as many as it shows centered on the cursor, each row the cursor's mark and
//! its text fitted to the dialog, and what is typed to search shown over them.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::drawing::{cursor_mark, fit, Style, SPACE};
use crate::text::Text;
use crate::widgets::viewport::Window;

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
        let marked = format!("{}{}", cursor_mark(place == self.cursor), row.text);
        Text::styled(&fit(&marked, width), row.style)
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
    use crate::text::cell_width;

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
}
