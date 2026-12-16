// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the Chord dialog: its lists side by side under their headings, the sentence saying the chord picked and the
//! keyboard holding it, and the Borrow scale fly-out; and finds the row under a character of the drawing.

use std::ops::Range;

use llamatron_core::editing::word::ClosedSet;
use llamatron_drawing::text::{cell_width, Text};
use llamatron_drawing::viewport::center_item;
use llamatron_drawing::{
    cursor_mark, cursor_text, fit, marked_row, toggle_mark, Styles, PICKED_MARK, SELECTED_MARK,
};
use llamatron_model::file::constants::file_format::TENSIONS;
use llamatron_model::fundamentals::chord_text::in_title_case;
use llamatron_model::fundamentals::scale_types::SCALE_CATEGORIES;
use llamatron_model::objects::choices::note_doubling::NoteDoubling;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{fill, labels, marks, messages, shown};

use crate::chord_dialog::{
    row_of_scale_type, scale_types_in_row, ChordList, ChordPicker, NOT_BORROWED_ROW,
};
use crate::prelude::*;

/// Each list's width, in the lists' order.
const LIST_WIDTHS: [usize; 5] = [23, 8, 8, 8, 21];
const LIST_GAP: usize = 1;
/// The rows each list shows, under the heading's line.
pub const VISIBLE_ROWS: usize = 10;
const HEADING_LINES: usize = 1;
/// Fixed, so that the dialog keeps its height as the choice changes.
pub const SENTENCE_LINES: usize = 3;
const KEYBOARD_GAP: usize = 1;
const MIN_CATEGORY_WIDTH: usize = 4;
/// The dialog's lines around its lists: its title and the blank line under it, the lists' heading, and the blank line
/// under the lists.
const LINES_AROUND_LISTS: usize = 4;
/// The fly-out's lines above its sentences, level with the dialog's title, lists and the lines around them.
const FLYOUT_LINES: usize = VISIBLE_ROWS + LINES_AROUND_LISTS;
/// The fly-out's title and the blank line under it.
const FLYOUT_TITLE_LINES: usize = 2;
/// A row the cursor is not on, which the cursor's mark leaves blank.
const UNSELECTED: bool = false;

fn scale_type_name(kind: &str) -> String {
    in_title_case(&as_words(kind))
}

impl ChordPicker {
    fn scale_row_text(&self, row: usize) -> String {
        if row == NOT_BORROWED_ROW {
            return messages::MSG_SCALE_NOT_BORROWED.to_string();
        }
        let (name, kinds) = SCALE_CATEGORIES[row - 1];
        let borrowed = self.kind.as_deref();
        let Some(kind) =
            borrowed.filter(|kind| kinds.contains(kind) && row == row_of_scale_type(Some(kind)))
        else {
            return shown::flyout_closed(name);
        };
        let chosen = scale_type_name(kind);
        let bare = shown::flyout_chosen("", &chosen);
        let used_width = cell_width(cursor_mark(UNSELECTED)) + cell_width(&bare);
        let room = LIST_WIDTHS[ChordList::Scale.index()].saturating_sub(used_width);
        if room < MIN_CATEGORY_WIDTH {
            return named(
                marks::MSG_FLYOUT_CHOSEN_ALONE,
                &[(fill::CHOSEN, chosen.as_str().into())],
            );
        }
        shown::flyout_chosen(fit(name, room).trim_end(), &chosen)
    }

    fn row_text(&self, list: ChordList, index: usize) -> String {
        match list {
            ChordList::Quality => self.offer.quality_names[index].clone(),
            ChordList::Inversion => self.offer.inversions[index]
                .map_or(marks::MSG_NONE_SHOWN.to_string(), |inversion| inversion.to_string()),
            ChordList::Double => self.doublings[index].as_deref().map_or(
                marks::MSG_NONE_SHOWN.to_string(),
                |doubling| {
                    NoteDoubling::from_word(doubling)
                        .map_or(doubling, |value| value.shown_name())
                        .to_string()
                },
            ),
            ChordList::Tension => {
                let tension = TENSIONS[index].0;
                let mark = toggle_mark(self.picked.iter().any(|each| each == tension));
                format!("{mark} {tension}")
            }
            ChordList::Scale => self.scale_row_text(index),
        }
    }

    /// The rows of a list shown, the chosen row in the middle where the list is longer than the rows shown.
    fn shown_rows(&self, list: ChordList) -> Range<usize> {
        center_item(self.count(list), self.chosen_row(list), VISIBLE_ROWS)
    }

    fn list_lines(&self, list: ChordList) -> Vec<Text> {
        let width = LIST_WIDTHS[list.index()];
        let mut lines: Vec<Text> =
            self.shown_rows(list).map(|index| self.list_row(list, index)).collect();
        lines.resize(VISIBLE_ROWS, Text::plain(&" ".repeat(width)));
        lines
    }

    fn list_row(&self, list: ChordList, index: usize) -> Text {
        let width = LIST_WIDTHS[list.index()];
        let text = self.row_text(list, index);
        if index != self.chosen_row(list) {
            return marked_row(UNSELECTED, &text, width, Styles::PLAIN);
        }
        let (mark, style) = if list == self.list {
            (SELECTED_MARK, Styles::CURSOR_HERE)
        } else {
            (PICKED_MARK, Styles::CURSOR)
        };
        let mut line = Text::default();
        line.append(mark, Styles::CURSOR);
        line.append(&fit(&text, width.saturating_sub(cell_width(mark))), style);
        line
    }

    fn heading_line(&self) -> Text {
        let mut line = Text::default();
        for (index, list) in self.lists.iter().enumerate() {
            let heading = match *list {
                ChordList::Quality => labels::ColumnHeadings::SELECT_QUALITY,
                ChordList::Inversion => labels::ColumnHeadings::INVERSION,
                ChordList::Double => labels::ColumnHeadings::DOUBLE,
                ChordList::Tension => labels::ColumnHeadings::TENSIONS,
                ChordList::Scale => labels::ColumnHeadings::BORROW_SCALE,
            };
            let text = fit(
                &format!("{}{heading}", " ".repeat(cell_width(cursor_mark(UNSELECTED)))),
                LIST_WIDTHS[list.index()],
            );
            line.append(&text, if *list == self.list { Styles::BOLD } else { Styles::DIM });
            if index < self.lists.len() - 1 {
                line.append(&" ".repeat(LIST_GAP), Styles::PLAIN);
            }
        }
        line
    }

    /// The cells the lists take across, with the gaps between them.
    pub fn width(&self) -> usize {
        let lists: usize = self.lists.iter().map(|list| LIST_WIDTHS[list.index()]).sum();
        lists + LIST_GAP * self.lists.len().saturating_sub(1)
    }

    /// The sentences saying the chord, at most their fixed number of lines, each cut to a width, padded to that
    /// number.
    pub fn sentence_lines(sentences: &[String], width: usize) -> Vec<Text> {
        let mut lines: Vec<Text> = sentences
            .iter()
            .take(SENTENCE_LINES)
            .map(|text| Text::plain(fit(text, width).trim_end()))
            .collect();
        lines.resize(SENTENCE_LINES, Text::default());
        lines
    }

    /// The lists under their headings, then a blank line, the sentences saying the chord and, where there is one, the
    /// keyboard holding it, as many lines whatever the sentences say.
    pub fn lines(
        &self,
        sentences: &[String],
        keyboard: Option<Vec<Text>>,
        width: usize,
    ) -> Vec<Text> {
        let columns: Vec<Vec<Text>> =
            self.lists.iter().map(|list| self.list_lines(*list)).collect();
        let mut lines = vec![self.heading_line()];
        for row in 0..VISIBLE_ROWS {
            let mut line = Text::default();
            for (index, column) in columns.iter().enumerate() {
                line.append_text(&column[row]);
                if index < columns.len() - 1 {
                    line.append(&" ".repeat(LIST_GAP), Styles::PLAIN);
                }
            }
            lines.push(line);
        }
        lines.push(Text::default());
        let said = sentences.len().min(SENTENCE_LINES);
        lines.extend(ChordPicker::sentence_lines(sentences, width).into_iter().take(said));
        if let Some(keyboard) = keyboard {
            lines.extend((0..KEYBOARD_GAP).map(|_| Text::default()));
            lines.extend(keyboard);
        }
        lines.extend((said..SENTENCE_LINES).map(|_| Text::default()));
        lines
    }

    /// The fly-out of a Borrow scale row, where it is open: its title, then the row's scale types, the cursor on one,
    /// padded to stand level with the dialog's title, lists and the lines around them.
    pub fn flyout_lines(&self) -> Option<Vec<Text>> {
        let row = self.flyout?;
        let (name, kinds) = SCALE_CATEGORIES[row - 1];
        let title = named(marks::MSG_FLYOUT_TITLE, &[(fill::NAME, name.into())]);
        let mut lines = vec![Text::styled(&title, Styles::BOLD)];
        lines.resize(FLYOUT_TITLE_LINES, Text::default());
        for (index, kind) in kinds.iter().enumerate() {
            let here = index == self.flyout_row;
            let mut line = cursor_text(here);
            line.append(&scale_type_name(kind), if here { Styles::BOLD } else { Styles::PLAIN });
            lines.push(line);
        }
        lines.resize(lines.len().max(FLYOUT_LINES), Text::default());
        Some(lines)
    }

    /// The list and its row drawn at a character of `lines`, by its line and column; none on a heading, a gap or a
    /// blank row.
    pub fn row_at(&self, line: usize, column: usize) -> Option<(ChordList, usize)> {
        let shown = line.checked_sub(HEADING_LINES).filter(|shown| *shown < VISIBLE_ROWS)?;
        let mut left = 0;
        for list in &self.lists {
            let right = left + LIST_WIDTHS[list.index()];
            if (left..right).contains(&column) {
                return self.shown_rows(*list).nth(shown).map(|row| (*list, row));
            }
            left = right + LIST_GAP;
        }
        None
    }

    /// Where the cursor's row of its list is drawn in `lines`: its line, its first column and its width.
    pub fn cursor_cell(&self) -> (usize, usize, usize) {
        let place = self.lists.iter().position(|list| *list == self.list).unwrap_or(0);
        let left: usize =
            self.lists[..place].iter().map(|list| LIST_WIDTHS[list.index()] + LIST_GAP).sum();
        let shown = self.chosen_row(self.list) - self.shown_rows(self.list).start;
        (HEADING_LINES + shown, left, LIST_WIDTHS[self.list.index()])
    }

    /// The line of `flyout_lines` the fly-out's cursor is drawn on, where it is open.
    pub fn flyout_cursor(&self) -> Option<usize> {
        self.flyout.map(|_| FLYOUT_TITLE_LINES + self.flyout_row)
    }

    /// The row of the open fly-out drawn at a line of its lines; none on its title or past its rows.
    pub fn flyout_row_at(&self, line: usize) -> Option<usize> {
        let kinds = scale_types_in_row(self.flyout?);
        line.checked_sub(FLYOUT_TITLE_LINES).filter(|row| *row < kinds.len())
    }
}
