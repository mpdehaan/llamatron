// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the Chord window's lists side by side under their headings, and the Borrow scale fly-out; and finds the row
//! under a character of the drawing.

use std::ops::Range;

use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format::TENSIONS;
use llamatron_model::objects::choices::note_doubling::NoteDoubling;
use llamatron_model::objects::choices::written_chord::chord_said;
use llamatron_model::objects::pattern::chord_choice::ChordChoice;
use llamatron_model::pages::chord_lists::{
    doubling_on, inversion_on, quality_on, row_of_scale_type, scale_category, ChordList,
};
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{fill, marks, messages, named, shown};

use crate::text::{cell_width, Text};
use crate::viewport::center_item;
use crate::{
    cursor_mark, cursor_text, fit, marked_row, toggle_mark, Styles, PICKED_MARK, SELECTED_MARK,
    SPACE,
};

/// Each list's width, in the lists' order.
const LIST_WIDTHS: [usize; ChordList::ALL.len()] = [23, 8, 8, 8, 21];
const LIST_GAP: usize = 1;
/// The rows each list shows, under the heading's line.
pub const VISIBLE_ROWS: usize = 10;
const HEADING_LINES: usize = 1;
const MIN_CATEGORY_WIDTH: usize = 4;
/// The fly-out's title and the blank line under it.
pub const FLYOUT_TITLE_LINES: usize = 2;
/// The top and the bottom of the fly-out's box.
const FLYOUT_BOX_EDGES: usize = 2;
/// A row the cursor is not on, which the cursor's mark leaves blank.
const UNSELECTED: bool = false;

/// The lists as their drawing reads them. A type of the drawing's own, since the drawing is below the session, whose
/// page of the chord has these.
pub struct ChordListsDrawing<'a> {
    pub choice: &'a ChordChoice,
    /// The row chosen on each list or its cursor's, by the list's place among every list.
    pub rows: [usize; ChordList::ALL.len()],
    /// The list the cursor is on; none where the cursor is beside the lists.
    pub list: Option<ChordList>,
    /// The Borrow scale row whose fly-out is open, with the row of the fly-out under its cursor.
    pub flyout: Option<(usize, usize)>,
}

fn scale_type_name(kind: &str) -> String {
    as_title(&as_words(kind))
}

fn quality_text(row: usize) -> String {
    let Some(symbol) = quality_on(row) else {
        return messages::MSG_QUALITY_SINGLE_NOTE.to_string();
    };
    let words = [(fill::SYMBOL, symbol.into()), (fill::NAME, chord_said(symbol).into())];
    named(marks::MSG_CHORD_SYMBOL_NAMED, &words)
}

fn doubling_text(row: usize) -> &'static str {
    let Some(doubling) = doubling_on(row) else { return marks::MSG_NONE_SHOWN };
    NoteDoubling::from_word(doubling).map_or(doubling, |value| value.shown_name())
}

/// The lines of the box of the longest fly-out.
fn longest_flyout_box() -> usize {
    let categories = (0..ChordList::Scale.row_count()).filter_map(scale_category);
    let longest = categories.map(|(_, kinds)| kinds.len()).max().unwrap_or(0);
    longest + FLYOUT_TITLE_LINES + FLYOUT_BOX_EDGES
}

/// The cells the lists take across, with the gaps between them.
pub fn width() -> usize {
    LIST_WIDTHS.iter().sum::<usize>() + LIST_GAP * (LIST_WIDTHS.len() - 1)
}

impl ChordListsDrawing<'_> {
    fn row(&self, list: ChordList) -> usize {
        self.rows[list.index()]
    }

    fn scale_row_text(&self, row: usize) -> String {
        let Some((name, kinds)) = scale_category(row) else {
            return messages::MSG_SCALE_NOT_BORROWED.to_string();
        };
        let kind = self.choice.kind.as_deref();
        let is_chosen_here =
            |kind: &&str| kinds.contains(kind) && row == row_of_scale_type(Some(kind));
        let Some(kind) = kind.filter(is_chosen_here) else {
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

    fn row_text(&self, list: ChordList, row: usize) -> String {
        match list {
            ChordList::Quality => quality_text(row),
            ChordList::Inversion => inversion_on(row)
                .map_or(marks::MSG_NONE_SHOWN.to_string(), |inversion| inversion.to_string()),
            ChordList::Double => doubling_text(row).to_string(),
            ChordList::Tension => {
                let tension = TENSIONS[row].0;
                let mark = toggle_mark(self.choice.tensions.iter().any(|each| each == tension));
                format!("{mark} {tension}")
            }
            ChordList::Scale => self.scale_row_text(row),
        }
    }

    /// The rows of a list shown, the chosen row in the middle where the list is longer than the rows shown.
    fn shown_rows(&self, list: ChordList) -> Range<usize> {
        center_item(list.row_count(), self.row(list), VISIBLE_ROWS)
    }

    fn list_lines(&self, list: ChordList) -> Vec<Text> {
        let width = LIST_WIDTHS[list.index()];
        let mut lines: Vec<Text> =
            self.shown_rows(list).map(|row| self.list_row(list, row)).collect();
        lines.resize(VISIBLE_ROWS, Text::plain(&SPACE.repeat(width)));
        lines
    }

    fn list_row(&self, list: ChordList, row: usize) -> Text {
        let width = LIST_WIDTHS[list.index()];
        let text = self.row_text(list, row);
        if row != self.row(list) {
            return marked_row(UNSELECTED, &text, width, Styles::PLAIN);
        }
        let (mark, style) = if Some(list) == self.list {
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
        let headings = ChordList::ALL.map(|list| {
            let indent = SPACE.repeat(cell_width(cursor_mark(UNSELECTED)));
            let text = fit(&format!("{indent}{}", list.heading()), LIST_WIDTHS[list.index()]);
            Text::styled(&text, if Some(list) == self.list { Styles::BOLD } else { Styles::DIM })
        });
        side_by_side(&headings)
    }

    /// The lists under their headings, over as many blank lines as the box of the longest fly-out covers past them.
    pub fn lines(&self) -> Vec<Text> {
        let columns = ChordList::ALL.map(|list| self.list_lines(list));
        let mut lines = vec![self.heading_line()];
        lines.extend((0..VISIBLE_ROWS).map(|row| {
            let cells = columns.each_ref().map(|column| column[row].clone());
            side_by_side(&cells)
        }));
        lines.resize(longest_flyout_box().max(lines.len() + 1), Text::default());
        lines
    }

    /// The fly-out of a Borrow scale row, where it is open: its title, then the row's scale types, the cursor on one.
    pub fn flyout_lines(&self) -> Option<Vec<Text>> {
        let (row, flyout_row) = self.flyout?;
        let (name, kinds) = scale_category(row)?;
        let title = named(marks::MSG_FLYOUT_TITLE, &[(fill::NAME, name.into())]);
        let mut lines = vec![Text::styled(&title, Styles::BOLD)];
        lines.resize(FLYOUT_TITLE_LINES, Text::default());
        lines.extend(kinds.iter().enumerate().map(|(index, kind)| {
            let here = index == flyout_row;
            let mut line = cursor_text(here);
            line.append(&scale_type_name(kind), if here { Styles::BOLD } else { Styles::PLAIN });
            line
        }));
        Some(lines)
    }

    /// The list and its row drawn at a character of `lines`, by its line and column; none on a heading, a gap or a
    /// blank row.
    pub fn row_at(&self, line: usize, column: usize) -> Option<(ChordList, usize)> {
        let shown = line.checked_sub(HEADING_LINES).filter(|shown| *shown < VISIBLE_ROWS)?;
        let mut left = 0;
        for list in ChordList::ALL {
            let right = left + LIST_WIDTHS[list.index()];
            if (left..right).contains(&column) {
                return self.shown_rows(list).nth(shown).map(|row| (list, row));
            }
            left = right + LIST_GAP;
        }
        None
    }

    /// Where the cursor's row of its list is drawn in `lines`: its line, its first column and its width; none where the
    /// cursor is beside the lists.
    pub fn cursor_cell(&self) -> Option<(usize, usize, usize)> {
        let list = self.list?;
        let before = &LIST_WIDTHS[..list.index()];
        let left: usize = before.iter().map(|width| width + LIST_GAP).sum();
        let shown = self.row(list) - self.shown_rows(list).start;
        Some((HEADING_LINES + shown, left, LIST_WIDTHS[list.index()]))
    }

    /// The line of `flyout_lines` the fly-out's cursor is drawn on, where it is open.
    pub fn flyout_cursor(&self) -> Option<usize> {
        self.flyout.map(|(_, flyout_row)| FLYOUT_TITLE_LINES + flyout_row)
    }

    /// The row of the open fly-out drawn at a line of its lines; none on its title or past its rows.
    pub fn flyout_row_at(&self, line: usize) -> Option<usize> {
        let (_, kinds) = scale_category(self.flyout?.0)?;
        line.checked_sub(FLYOUT_TITLE_LINES).filter(|row| *row < kinds.len())
    }
}

/// A line of each list's own part of it, the gaps between the lists left blank.
fn side_by_side(cells: &[Text]) -> Text {
    let mut line = Text::default();
    for (index, cell) in cells.iter().enumerate() {
        if index > 0 {
            line.append(&SPACE.repeat(LIST_GAP), Styles::PLAIN);
        }
        line.append_text(cell);
    }
    line
}
