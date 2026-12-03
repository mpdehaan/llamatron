// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the Chord dialog.

use llamatron_names::file_format::TENSIONS;
use llamatron_names::fill;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks, messages, named, shown};

use crate::dialogs::chord::{
    row_of_scale_type, ChordDialog, DIALOG_BORDERS, DOUBLE_LIST, INVERSION_LIST, KEYBOARD_GAP,
    KEYBOARD_LINES, LINES_AROUND_LISTS, LIST_GAP, LIST_WIDTHS, MIN_CATEGORY_WIDTH,
    NOT_BORROWED_ROW, QUALITY_LIST, SCALE_LIST, SENTENCE_LINES, TENSION_LIST, TITLE_LINES,
    UNLIMITED_WIDTH, VISIBLE_ROWS,
};
use crate::music::chord_text::in_title_case;
use crate::page_core::app::App;
use crate::page_core::page::Keyed;
use crate::screen::drawing::{
    cursor_mark, cursor_text, fit, marked_row, Style, PICKED_MARK, SELECTED_MARK,
};
use crate::screen::text::{cell_width, Text};
use crate::tables::choices::scales::SCALE_CATEGORIES;
use crate::widgets::panels::dialog::DIALOG_MARGIN;
use crate::widgets::panels::legend::Legend;
use crate::widgets::viewport::center_item;

fn scale_type_name(kind: &str) -> String {
    in_title_case(&as_words(kind))
}

fn pad_to_height(mut lines: Vec<Text>, height: usize) -> Vec<Text> {
    while lines.len() < height {
        lines.push(Text::default());
    }
    lines
}

impl ChordDialog {
    pub(super) fn scale_row_text(&self, row: usize) -> String {
        if row == NOT_BORROWED_ROW {
            return messages::MSG_SCALE_NOT_BORROWED.to_string();
        }
        let (name, kinds) = SCALE_CATEGORIES[row - 1];
        if let Some(kind) = self
            .kind
            .as_deref()
            .filter(|kind| kinds.contains(kind) && row == row_of_scale_type(Some(kind)))
        {
            let chosen = scale_type_name(kind);
            let bare = shown::flyout_chosen("", &chosen);
            let selected = false;
            let used_width = cell_width(cursor_mark(selected)) + cell_width(&bare);
            let room = LIST_WIDTHS[SCALE_LIST].saturating_sub(used_width);
            if room < MIN_CATEGORY_WIDTH {
                return named(
                    marks::MSG_FLYOUT_CHOSEN_ALONE,
                    &[(fill::CHOSEN, chosen.as_str().into())],
                );
            }
            return shown::flyout_chosen(fit(name, room).trim_end(), &chosen);
        }
        shown::flyout_closed(name)
    }

    pub(super) fn row_text(&self, list: usize, index: usize) -> String {
        match list {
            QUALITY_LIST => self.options.quality_names[index].clone(),
            INVERSION_LIST => self.options.inversions[index]
                .map_or(marks::MSG_NONE_SHOWN.to_string(), |inversion| {
                    inversion.to_string()
                }),
            DOUBLE_LIST => self.doublings[index].as_deref().map_or(
                marks::MSG_NONE_SHOWN.to_string(),
                |doubling| {
                    labels::MSG_DOUBLINGS
                        .iter()
                        .find(|(each, _)| *each == doubling)
                        .map_or(doubling.to_string(), |(_, label)| label.to_string())
                },
            ),
            TENSION_LIST => {
                let tension = TENSIONS[index].0;
                let mark = if self.picked.iter().any(|each| each == tension) {
                    marks::MSG_TOGGLE_ON
                } else {
                    marks::MSG_FIELD_TOGGLE_OFF
                };
                format!("{mark} {tension}")
            }
            _ => self.scale_row_text(index),
        }
    }

    pub(super) fn list_lines(&self, list: usize) -> Vec<Text> {
        let count = self.count(list);
        let chosen = self.chosen_rows[list];
        let width = LIST_WIDTHS[list];
        let mut lines: Vec<Text> = center_item(count, chosen, VISIBLE_ROWS)
            .map(|index| self.list_row(list, index))
            .collect();
        while lines.len() < VISIBLE_ROWS {
            lines.push(Text::plain(&" ".repeat(width)));
        }
        lines
    }

    pub(super) fn list_row(&self, list: usize, index: usize) -> Text {
        let width = LIST_WIDTHS[list];
        let text = self.row_text(list, index);
        if index != self.chosen_rows[list] {
            let away = false;
            return marked_row(away, &text, width, Style::PLAIN);
        }
        let (mark, style) = if list == self.list {
            (SELECTED_MARK, Style::CURSOR_HERE)
        } else {
            (PICKED_MARK, Style::CURSOR)
        };
        let mut line = Text::default();
        line.append(mark, Style::CURSOR);
        line.append(&fit(&text, width.saturating_sub(cell_width(mark))), style);
        line
    }

    pub(super) fn heading_line(&self) -> Text {
        let mut line = Text::default();
        for (index, list) in self.lists.iter().enumerate() {
            let heading = match *list {
                QUALITY_LIST => labels::Column::SELECT_QUALITY,
                INVERSION_LIST => labels::Column::INVERSION,
                DOUBLE_LIST => labels::Column::DOUBLE,
                TENSION_LIST => labels::Column::TENSIONS,
                _ => labels::Column::BORROW_SCALE,
            };
            let text = fit(
                &format!("{}{heading}", " ".repeat(cell_width(cursor_mark(false)))),
                LIST_WIDTHS[*list],
            );
            line.append(
                &text,
                if *list == self.list {
                    Style::BOLD
                } else {
                    Style::DIM
                },
            );
            if index < self.lists.len() - 1 {
                line.append(&" ".repeat(LIST_GAP), Style::PLAIN);
            }
        }
        line
    }

    pub(super) fn sentence_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let sentences: Vec<Text> = (self.options.describe)(app, &self.choice())
            .iter()
            .take(SENTENCE_LINES)
            .map(|text| Text::plain(fit(text, width).trim_end()))
            .collect();
        pad_to_height(sentences, SENTENCE_LINES)
    }

    pub(super) fn legend_lines(&self, width: usize) -> Vec<Text> {
        let most = self
            .lists
            .iter()
            .map(|list| {
                Legend {
                    keys: &self.list_keys(*list),
                }
                .lines(width)
                .len()
            })
            .max()
            .unwrap_or(0);
        pad_to_height(
            Legend {
                keys: &self.list_keys(self.list),
            }
            .lines(width),
            most,
        )
    }

    pub(super) fn preferred_width(&self) -> usize {
        self.lists
            .iter()
            .map(|list| {
                Legend {
                    keys: &self.list_keys(*list),
                }
                .lines(UNLIMITED_WIDTH)
                .first()
                .map_or(0, Text::cell_len)
            })
            .max()
            .unwrap_or(0)
            + DIALOG_MARGIN
    }

    pub(super) fn keyboard_fits(&self, app: &App, width: usize) -> bool {
        let without = TITLE_LINES
            + 1
            + VISIBLE_ROWS
            + 1
            + SENTENCE_LINES
            + 1
            + self.legend_lines(width).len()
            + DIALOG_BORDERS;
        app.screen.height >= without + KEYBOARD_GAP + KEYBOARD_LINES
    }

    pub(super) fn sentences_and_keyboard(&self, app: &App, width: usize) -> Vec<Text> {
        let keyboard = match &self.options.keyboard {
            Some(keyboard) if self.keyboard_fits(app, width) => keyboard(app, &self.choice()),
            _ => None,
        };
        let Some(keyboard) = keyboard else {
            return self.sentence_lines(app, width);
        };
        let sentences: Vec<Text> = (self.options.describe)(app, &self.choice())
            .iter()
            .take(SENTENCE_LINES)
            .map(|text| Text::plain(fit(text, width).trim_end()))
            .collect();
        let left = SENTENCE_LINES - sentences.len();
        let mut lines = sentences;
        lines.extend((0..KEYBOARD_GAP).map(|_| Text::default()));
        lines.extend(keyboard);
        lines.extend((0..left).map(|_| Text::default()));
        lines
    }

    pub(super) fn lines(&self, app: &App, width: usize) -> Vec<Text> {
        let columns: Vec<Vec<Text>> = self
            .lists
            .iter()
            .map(|list| self.list_lines(*list))
            .collect();
        let mut lines = vec![self.heading_line()];
        for row in 0..VISIBLE_ROWS {
            let mut line = Text::default();
            for (index, column) in columns.iter().enumerate() {
                line.append_text(&column[row]);
                if index < columns.len() - 1 {
                    line.append(&" ".repeat(LIST_GAP), Style::PLAIN);
                }
            }
            lines.push(line);
        }
        lines.push(Text::default());
        lines.extend(self.sentences_and_keyboard(app, width));
        lines
    }

    pub(super) fn flyout_lines(&self, app: &App, width: usize) -> Option<Vec<Text>> {
        let row = self.flyout?;
        let (name, kinds) = SCALE_CATEGORIES[row - 1];
        let mut lines = vec![
            Text::styled(
                &named(marks::MSG_FLYOUT_TITLE, &[(fill::NAME, name.into())]),
                Style::BOLD,
            ),
            Text::default(),
        ];
        for (index, kind) in kinds.iter().enumerate() {
            let here = index == self.flyout_row;
            let mut line = cursor_text(here);
            line.append(
                &scale_type_name(kind),
                if here { Style::BOLD } else { Style::PLAIN },
            );
            lines.push(line);
        }
        // Keeps the sentences level with those of the dialog under the flyout.
        let mut lines = pad_to_height(lines, VISIBLE_ROWS + LINES_AROUND_LISTS);
        lines.extend(self.sentence_lines(app, width));
        lines.push(Text::default());
        lines.extend(
            Legend {
                keys: &self.keys(app),
            }
            .lines(width),
        );
        Some(lines)
    }
}
