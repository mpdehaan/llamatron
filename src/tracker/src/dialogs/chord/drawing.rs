// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Chord dialog is drawn: its lists side by side under their headings, the sentences and the keyboard under
//! them, its legend, and the flyout of a category's scale types over it.

use llamatron_model::schema::tables::file_format::TENSIONS;
use llamatron_names::fill;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::chord::{
    row_of_kind, ChordDialog, DIALOG_BORDERS, DOUBLE_LIST, INVERSION_LIST, KEYBOARD_GAP,
    KEYBOARD_LINES, LINES_AROUND_LISTS, LIST_GAP, LIST_WIDTHS, NOT_BORROWED_ROW, QUALITY_LIST,
    SCALE_LIST, SENTENCE_LINES, SHORTEST_CATEGORY_NAME, SHOWN, TENSION_LIST, TITLE_LINES, WIDEST,
};
use crate::music::chord_text::in_title_case;
use crate::tables::choices::scales::SCALE_CATEGORIES;
use crate::ui::app::App;
use crate::ui::drawing::{
    cursor_mark, cursor_text, fit, marked_row, Style, PICKED_MARK, SELECTED_MARK,
};
use crate::ui::page::Keyed;
use crate::ui::text::{cell_width, Text};
use crate::widgets::panels::dialog::DIALOG_MARGIN;
use crate::widgets::panels::legend::Legend;
use crate::widgets::viewport::Window;

/// A scale type's name in words, such as Harmonic Minor.
fn kind_words(kind: &str) -> String {
    in_title_case(&as_words(kind))
}

/// Lines made up to a height with blank ones.
fn filled(mut lines: Vec<Text>, height: usize) -> Vec<Text> {
    while lines.len() < height {
        lines.push(Text::default());
    }
    lines
}

impl ChordDialog {
    /// A row of the scale list: the row that borrows none, or a category drawn as a button, with the scale type borrowed
    /// after the name of the one that holds it.
    pub(super) fn scale_row_text(&self, row: usize) -> String {
        if row == NOT_BORROWED_ROW {
            return messages::MSG_SCALE_NOT_BORROWED.to_string();
        }
        let (name, kinds) = SCALE_CATEGORIES[row - 1];
        if let Some(kind) = self
            .kind
            .as_deref()
            .filter(|kind| kinds.contains(kind) && row == row_of_kind(Some(kind)))
        {
            let chosen = kind_words(kind);
            let bare = named(
                marks::MSG_FLYOUT_CHOSEN,
                &[
                    (fill::NAME, "".into()),
                    (fill::CHOSEN, chosen.as_str().into()),
                ],
            );
            let selected = false;
            let taken = cell_width(cursor_mark(selected)) + cell_width(&bare);
            let room = LIST_WIDTHS[SCALE_LIST].saturating_sub(taken);
            if room < SHORTEST_CATEGORY_NAME {
                return named(
                    marks::MSG_FLYOUT_CHOSEN_ALONE,
                    &[(fill::CHOSEN, chosen.as_str().into())],
                );
            }
            return named(
                marks::MSG_FLYOUT_CHOSEN,
                &[
                    (fill::NAME, fit(name, room).trim_end().into()),
                    (fill::CHOSEN, chosen.as_str().into()),
                ],
            );
        }
        named(marks::MSG_FLYOUT_CLOSED, &[(fill::NAME, name.into())])
    }

    pub(super) fn row_text(&self, part: usize, place: usize) -> String {
        match part {
            QUALITY_LIST => self.offer.quality_names[place].clone(),
            INVERSION_LIST => self.offer.inversions[place]
                .map_or(marks::MSG_NONE_SHOWN.to_string(), |inversion| {
                    inversion.to_string()
                }),
            DOUBLE_LIST => self.doublings[place].as_deref().map_or(
                marks::MSG_NONE_SHOWN.to_string(),
                |doubling| {
                    labels::MSG_DOUBLINGS
                        .iter()
                        .find(|(each, _)| *each == doubling)
                        .map_or(doubling.to_string(), |(_, said)| said.to_string())
                },
            ),
            TENSION_LIST => {
                let tension = TENSIONS[place].0;
                let mark = if self.picked.iter().any(|each| each == tension) {
                    marks::MSG_TOGGLE_ON
                } else {
                    marks::MSG_FIELD_TOGGLE_OFF
                };
                format!("{mark} {tension}")
            }
            _ => self.scale_row_text(place),
        }
    }

    /// A list's rows as drawn: SHOWN of them around its chosen one, and blank ones under them so that the lists line up.
    pub(super) fn list_lines(&self, part: usize) -> Vec<Text> {
        let count = self.count(part);
        let chosen = self.places[part];
        let width = LIST_WIDTHS[part];
        let mut lines: Vec<Text> = Window::centered_on(count, chosen, SHOWN)
            .map(|place| self.list_row(part, place))
            .collect();
        while lines.len() < SHOWN {
            lines.push(Text::plain(&" ".repeat(width)));
        }
        lines
    }

    /// One row of a list: its chosen one in the cursor's color, marked by the cursor where the cursor is in this list and
    /// by the chosen mark where it is in another, so that the cursor's mark shows once and every list's choice shows.
    pub(super) fn list_row(&self, part: usize, place: usize) -> Text {
        let width = LIST_WIDTHS[part];
        let text = self.row_text(part, place);
        if place != self.places[part] {
            let away = false;
            return marked_row(away, &text, width, Style::PLAIN);
        }
        let (mark, style) = if part == self.part {
            (SELECTED_MARK, Style::CURSOR_HERE)
        } else {
            (PICKED_MARK, Style::CURSOR)
        };
        let mut line = Text::default();
        line.append(mark, Style::CURSOR);
        line.append(&fit(&text, width.saturating_sub(cell_width(mark))), style);
        line
    }

    /// The headings over the lists, each after the room a cursor's mark takes, the chosen list's bold and the others dim.
    pub(super) fn heading_line(&self) -> Text {
        let mut line = Text::default();
        for (place, part) in self.parts.iter().enumerate() {
            let heading = match *part {
                QUALITY_LIST => labels::Column::SELECT_QUALITY,
                INVERSION_LIST => labels::Column::INVERSION,
                DOUBLE_LIST => labels::Column::DOUBLE,
                TENSION_LIST => labels::Column::TENSIONS,
                _ => labels::Column::BORROW_SCALE,
            };
            let text = fit(
                &format!("{}{heading}", " ".repeat(cell_width(cursor_mark(false)))),
                LIST_WIDTHS[*part],
            );
            line.append(
                &text,
                if *part == self.part {
                    Style::BOLD
                } else {
                    Style::DIM
                },
            );
            if place < self.parts.len() - 1 {
                line.append(&" ".repeat(LIST_GAP), Style::PLAIN);
            }
        }
        line
    }

    /// What is said of the choice, as SENTENCE_LINES lines.
    pub(super) fn sentence_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let said: Vec<Text> = (self.offer.said)(app, &self.choice())
            .iter()
            .take(SENTENCE_LINES)
            .map(|text| Text::plain(fit(text, width).trim_end()))
            .collect();
        filled(said, SENTENCE_LINES)
    }

    /// The keys of the cursor's list, in as many lines as the list with the most keys takes.
    pub(super) fn legend_lines(&self, width: usize) -> Vec<Text> {
        let most = self
            .parts
            .iter()
            .map(|part| {
                Legend {
                    keys: &self.list_keys(*part),
                }
                .lines(width)
                .len()
            })
            .max()
            .unwrap_or(0);
        filled(
            Legend {
                keys: &self.list_keys(self.part),
            }
            .lines(width),
            most,
        )
    }

    /// The width at which every list's keys fit on one line, so that the dialog is one size on every list.
    pub(super) fn wanted_width(&self) -> usize {
        self.parts
            .iter()
            .map(|part| {
                Legend {
                    keys: &self.list_keys(*part),
                }
                .lines(WIDEST)
                .first()
                .map_or(0, Text::cell_len)
            })
            .max()
            .unwrap_or(0)
            + DIALOG_MARGIN
    }

    /// Whether the console is tall enough for the dialog with the keyboard under its sentences.
    pub(super) fn has_room_for_keyboard(&self, app: &App, width: usize) -> bool {
        let without = TITLE_LINES
            + 1
            + SHOWN
            + 1
            + SENTENCE_LINES
            + 1
            + self.legend_lines(width).len()
            + DIALOG_BORDERS;
        app.screen.height >= without + KEYBOARD_GAP + KEYBOARD_LINES
    }

    /// What is said of the choice and then, where the scale is known for certain and the console has the room, the
    /// keyboard one blank line under the last sentence, the lines left over under it so that the dialog keeps its height.
    pub(super) fn sentences_and_keyboard(&self, app: &App, width: usize) -> Vec<Text> {
        let keyboard = match &self.offer.keyboard {
            Some(keyboard) if self.has_room_for_keyboard(app, width) => {
                keyboard(app, &self.choice())
            }
            _ => None,
        };
        let Some(keyboard) = keyboard else {
            return self.sentence_lines(app, width);
        };
        let said: Vec<Text> = (self.offer.said)(app, &self.choice())
            .iter()
            .take(SENTENCE_LINES)
            .map(|text| Text::plain(fit(text, width).trim_end()))
            .collect();
        let left = SENTENCE_LINES - said.len();
        let mut lines = said;
        lines.extend((0..KEYBOARD_GAP).map(|_| Text::default()));
        lines.extend(keyboard);
        lines.extend((0..left).map(|_| Text::default()));
        lines
    }

    pub(super) fn lines(&self, app: &App, width: usize) -> Vec<Text> {
        let columns: Vec<Vec<Text>> = self
            .parts
            .iter()
            .map(|part| self.list_lines(*part))
            .collect();
        let mut lines = vec![self.heading_line()];
        for row in 0..SHOWN {
            let mut line = Text::default();
            for (place, column) in columns.iter().enumerate() {
                line.append_text(&column[row]);
                if place < columns.len() - 1 {
                    line.append(&" ".repeat(LIST_GAP), Style::PLAIN);
                }
            }
            lines.push(line);
        }
        lines.push(Text::default());
        lines.extend(self.sentences_and_keyboard(app, width));
        lines
    }

    /// The open flyout's lines: its category as the heading, its scale types with the cursor's marked, what the chord
    /// comes to, and its own keys.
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
        for (place, kind) in kinds.iter().enumerate() {
            let here = place == self.flyout_place;
            let mut line = cursor_text(here);
            line.append(
                &kind_words(kind),
                if here { Style::BOLD } else { Style::PLAIN },
            );
            lines.push(line);
        }
        // The scale types take the room the lists take underneath, so that the sentences and the keys sit where the dialog's do.
        let mut lines = filled(lines, SHOWN + LINES_AROUND_LISTS);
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
