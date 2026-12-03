// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Grouped Choice dialog: a picker whose choices lie under headings that
//! open and close, and that still searches every choice as you type.

use llamatron_names::{characters, fill};
use llamatron_strings::{marks, named};

use crate::dialogs::{ChoiceDialog, Pick};
use crate::keybindings::{Binding, GroupedChoiceDialog as Keys, KeyClass};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::{arrow_step, stepped_place, Step};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::Text;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::panels::picker::{Picker, PickerRow};
use crate::widgets::panels::tree_view::OpenHeadings;

/// How many rows the list shows around the cursor, as every picker does.
const SHOWN_ROWS: usize = 12;

/// KeyTable choices under headings, each closed until opened, and answers with the chosen item's place in the whole list.
/// With nothing typed, the cursor moves over the headings and the choices of the open ones: Space or ENTER on a heading
/// opens or closes it, PgUp and PgDn jump between headings, and ENTER on a choice picks it. Typing searches every choice,
/// with no headings, as any picker does. The headings left open are kept for the session, so that the next Munge dialog
/// opens as this one was left.
pub struct GroupedChoiceDialog {
    choices: ChoiceDialog,
    headings: Vec<String>,
    sizes: Vec<usize>,
    opened: OpenHeadings,
    row: usize,
}

/// A row the cursor moves over: a heading by its number, and under an open one each choice by its place in the whole list.
type GroupRow = (usize, Option<usize>);

/// A group of a grouped picker: its heading, and the rows under it.
pub struct Group<T> {
    pub heading: String,
    pub picks: Vec<Pick<T>>,
}

impl GroupedChoiceDialog {
    /// Take the groups in the order shown, the headings open, and what runs with the value of the row chosen.
    pub fn new<T: 'static>(
        title: &str,
        groups: Vec<Group<T>>,
        opened: OpenHeadings,
        then: impl FnMut(&mut App, &T) + 'static,
    ) -> GroupedChoiceDialog {
        let headings = groups.iter().map(|group| group.heading.clone()).collect();
        let sizes = groups.iter().map(|group| group.picks.len()).collect();
        let picks = groups.into_iter().flat_map(|group| group.picks).collect();
        GroupedChoiceDialog {
            choices: ChoiceDialog::running(title, picks, 0, then),
            headings,
            sizes,
            opened,
            row: 0,
        }
    }

    /// What the cursor moves over with nothing typed: each heading, and the choices of the open ones under it.
    fn rows(&self) -> Vec<GroupRow> {
        let mut rows = Vec::new();
        let mut first = 0;
        for (number, heading) in self.headings.iter().enumerate() {
            rows.push((number, None));
            if self.opened.is_open(heading) {
                rows.extend((first..first + self.sizes[number]).map(|place| (number, Some(place))));
            }
            first += self.sizes[number];
        }
        rows
    }

    fn heading_here(&self) -> &str {
        &self.headings[self.rows()[self.row].0]
    }

    fn on_heading(&self) -> bool {
        self.rows()[self.row].1.is_none()
    }

    fn searching(&self) -> bool {
        !self.choices.list.typed.is_empty()
    }

    /// Move to the heading before or after the cursor, staying put at either end.
    fn jump(&mut self, step: Step) {
        let headings: Vec<usize> = self
            .rows()
            .iter()
            .enumerate()
            .filter(|(_, (_, choice))| choice.is_none())
            .map(|(place, _)| place)
            .collect();
        let found = if step == Step::Back {
            headings.iter().rev().find(|place| **place < self.row)
        } else {
            headings.iter().find(|place| **place > self.row)
        };
        if let Some(place) = found {
            self.row = *place;
        }
    }

    /// The row of a choice where its heading is open, and its heading's row otherwise.
    fn row_showing(&self, place: usize) -> usize {
        let rows = self.rows();
        if let Some(found) = rows.iter().position(|(_, choice)| *choice == Some(place)) {
            return found;
        }
        let mut first = 0;
        for (number, size) in self.sizes.iter().enumerate() {
            if place < first + size {
                return rows
                    .iter()
                    .position(|row| *row == (number, None))
                    .unwrap_or(0);
            }
            first += size;
        }
        0
    }

    /// The list's lines with nothing typed: the headings, each open or closed, and the choices of the open ones, around
    /// the cursor.
    fn lines(&self, width: usize) -> Vec<Text> {
        if self.searching() {
            return self.choices.lines(width);
        }
        let rows = self
            .rows()
            .iter()
            .map(|row| PickerRow::plain(self.row_text(*row)))
            .collect();
        let picker = Picker {
            rows,
            cursor: self.row,
            visible_count: SHOWN_ROWS,
        };
        picker.lines(width)
    }

    /// A row's text: a heading after its open or closed mark, or a choice under it.
    fn row_text(&self, (number, place): GroupRow) -> String {
        let Some(place) = place else {
            let mark = if self.opened.is_open(&self.headings[number]) {
                marks::MSG_SECTION_OPEN_MARK
            } else {
                marks::MSG_SECTION_CLOSED_MARK
            };
            return named(
                marks::MSG_GROUP_OF_CHOICES,
                &[
                    (fill::MARK, mark.into()),
                    (fill::NAME, self.headings[number].as_str().into()),
                ],
            );
        };
        named(
            marks::MSG_GROUPED_CHOICE,
            &[(fill::NAME, self.choices.list.options[place].as_str().into())],
        )
    }

    fn bind(binding: &'static Binding) -> KeyItem {
        KeyItem::of(&Keys::CLASS, binding)
    }
}

impl Named for GroupedChoiceDialog {
    fn name(&self) -> &'static str {
        "GroupedChoiceDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for GroupedChoiceDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.searching() {
            return self
                .choices
                .keys(app)
                .iter()
                .map(|item| Self::bind(item.binding))
                .collect();
        }
        BROWSING.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if self.searching() {
            self.choices.press(app, item, key);
            // Erasing the last typed character shows the headings again, the cursor on the choice the search was on.
            if !self.searching() {
                self.row = self.row_showing(self.choices.list.current);
            }
            return;
        }
        if let Some(act) = BROWSING.action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }

    fn takes_text(&self) -> bool {
        true
    }

    fn type_text(&mut self, app: &mut App, character: char) {
        self.choices.type_text(app, character);
    }
}

impl Dialog for GroupedChoiceDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        DialogFrame::titled(
            &self.choices.title,
            TitleKind::Confirm,
            &|inner| self.lines(inner),
            &keys,
        )
        .drawn(width)
    }
}

/// The dialog's keys while browsing: ESC, the arrows, ENTER to choose or to open or close the heading under the cursor,
/// PgUp and PgDn between headings, and a letter to start a search.
static BROWSING: KeyTable<GroupedChoiceDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |dialog, _, press| dialog.move_cursor(press.key),
        },
        KeyEntry {
            binding: &Keys::CHOOSE,
            when: |dialog, _| !dialog.on_heading(),
            action: |dialog, app, _| dialog.choose(app),
        },
        KeyEntry {
            binding: &Keys::OPEN,
            when: |dialog, _| dialog.on_heading() && !dialog.opened.is_open(dialog.heading_here()),
            action: |dialog, app, _| dialog.toggle_heading(app),
        },
        KeyEntry {
            binding: &Keys::CLOSE,
            when: |dialog, _| dialog.on_heading() && dialog.opened.is_open(dialog.heading_here()),
            action: |dialog, app, _| dialog.toggle_heading(app),
        },
        KeyEntry {
            binding: &Keys::SECTION,
            when: always,
            action: |dialog, _, press| dialog.jump(press.item.step_of(press.key)),
        },
        KeyEntry {
            binding: &Keys::START_SEARCH,
            when: always,
            action: |dialog, app, press| dialog.start_search(app, press.key),
        },
    ],
};

impl GroupedChoiceDialog {
    /// The cursor on the row above or below.
    fn move_cursor(&mut self, key: &str) {
        self.row = stepped_place(self.row, self.rows().len(), arrow_step(key));
    }

    /// The heading under the cursor opened where closed and closed where open, remembered for the session.
    fn toggle_heading(&mut self, app: &mut App) {
        let heading = self.heading_here().to_string();
        self.opened.toggle(&heading);
        app.session.open_munge_groups = self.opened.clone();
    }

    /// ENTER on a choice: the dialog closed with it as the answer.
    fn choose(&mut self, app: &mut App) {
        let Some(place) = self.rows()[self.row].1 else {
            return;
        };
        app.go_back();
        self.choices.chosen(app, place);
    }

    /// A letter: a search started with it.
    fn start_search(&mut self, app: &mut App, key: &str) {
        self.type_text(app, key.chars().next().unwrap_or(characters::SPACE));
    }
}
