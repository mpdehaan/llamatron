// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker open over the page, listing what can be chosen, the current choice marked and the cursor on a row: a
//! dropdown under the thing it opened from, or a dialog over the glass with OK and Cancel under its list, its rows in
//! tabs where the prompt's choice stands in tabs (Munge's); it chooses
//! the sidebar's pattern group shown, a choice field's value, a song of the set, or the answer to the prompt the
//! session waits on.

use std::ops::Range;

use llamatron_model::commands::bars::DIALOG_BUTTONS;
use llamatron_model::commands::dialog::ChoiceTab;
use llamatron_model::fields::picker::{FieldPicker, PickerChoice};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::FieldId;

use crate::description::button_bar::{enabled_buttons, UiBarButton};
use crate::description::details::UiTabLabel;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::subwindows::{dialog_tab, dialog_tab_at, stepped_tab};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// What a picker chooses.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPickerSubject {
    SidebarGroup,
    Field(FieldId),
    Songs,
    /// The prompt the session waits on, a row of its choice answering it.
    Prompt,
}

/// How a picker stands: a dropdown under the thing it opened from, or a dialog over the glass with its title and the
/// buttons under its list.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPickerFrame {
    Dropdown(UiDropdownAnchor),
    Dialog { title: String, buttons: Vec<UiBarButton> },
}

impl UiPickerFrame {
    /// A dialog over the glass with its title, OK and Cancel under its list.
    pub fn dialog(title: &str) -> UiPickerFrame {
        UiPickerFrame::Dialog { title: title.to_string(), buttons: enabled_buttons(DIALOG_BUTTONS) }
    }
}

/// A picker open: what it chooses, how it stands, its choices' rows of cells, the row of the current choice where one
/// is (none for Export's choices, where nothing is chosen yet), the row its cursor is on, which starts on the current
/// one, else on the first, and the tabs its rows stand in, none where they stand in one list; the tab shown is the
/// cursor's.
#[derive(Clone, Debug, PartialEq)]
pub struct UiPicker {
    pub subject: UiPickerSubject,
    frame: UiPickerFrame,
    rows: Vec<Vec<String>>,
    current: Option<usize>,
    pub cursor: usize,
    tabs: Vec<ChoiceTab>,
}

impl UiPicker {
    /// A picker of choices by their names alone.
    pub fn of_names(
        subject: UiPickerSubject,
        frame: UiPickerFrame,
        names: Vec<String>,
        current: Option<usize>,
    ) -> UiPicker {
        let rows = names.into_iter().map(|name| vec![name]).collect();
        UiPicker::opened(subject, frame, rows, current)
    }

    /// The picker of a choice field's choices, under the field, each choice with what it does where told.
    pub fn of_field(name: FieldId, anchor: UiTargetId, choices: &FieldPicker) -> UiPicker {
        let current = choices.current;
        let frame = UiPickerFrame::Dropdown(UiDropdownAnchor::Target(anchor));
        UiPicker::opened(UiPickerSubject::Field(name), frame, choice_rows(choices), Some(current))
    }

    /// A field asked as the prompt the session waits on: its choices, as the field's picker lists them, in a dialog over
    /// the glass titled as the field's prompt, OK and Cancel under its list, the cursor on the one it opens on, marked
    /// where told.
    pub fn asking_field(title: &str, choices: &FieldPicker, marks_current: bool) -> UiPicker {
        let frame = UiPickerFrame::dialog(title);
        let rows = choice_rows(choices);
        let current = marks_current.then_some(choices.current);
        let opened = UiPicker::opened(UiPickerSubject::Prompt, frame, rows, current);
        UiPicker { cursor: choices.current, ..opened }
    }

    fn opened(
        subject: UiPickerSubject,
        frame: UiPickerFrame,
        rows: Vec<Vec<String>>,
        current: Option<usize>,
    ) -> UiPicker {
        let cursor = current.unwrap_or_default();
        UiPicker { subject, frame, rows, current, cursor, tabs: Vec::new() }
    }

    /// The picker, its rows standing in tabs.
    pub fn in_tabs(self, tabs: Vec<ChoiceTab>) -> UiPicker {
        UiPicker { tabs, ..self }
    }

    /// Whether the picker stands as a dialog over the glass.
    pub fn is_dialog(&self) -> bool {
        matches!(self.frame, UiPickerFrame::Dialog { .. })
    }

    /// The subwindow the picker shows: the list of its choices, under the thing it opened from or in its dialog; where
    /// its rows stand in tabs, the tabs over the list of the cursor's tab, the other tabs' lists drawn unseen under it,
    /// so that choosing a tab never changes the dialog's size.
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let shown = self.shown_rows();
        let list = self.list(shown.clone());
        let subwindow = match &self.frame {
            UiPickerFrame::Dropdown(anchor) => UiSubwindowDescription::dropdown(*anchor, list),
            UiPickerFrame::Dialog { title, buttons } => UiSubwindowDescription::dialog(
                title,
                UiPageDescription::List(list),
                buttons.clone(),
            ),
        };
        if self.tabs.is_empty() {
            return subwindow;
        }
        subwindow.with_tabs(self.tab_labels(&shown), self.unseen_lists(&shown))
    }

    /// The row of the picker's tabs, the tab showing some rows chosen.
    fn tab_labels(&self, shown: &Range<usize>) -> Vec<UiTabLabel> {
        let label = |(at, tab): (usize, &ChoiceTab)| dialog_tab(at, tab.title, tab.rows == *shown);
        self.tabs.iter().enumerate().map(label).collect()
    }

    /// The lists of the tabs other than the one showing some rows, drawn unseen.
    fn unseen_lists(&self, shown: &Range<usize>) -> Vec<UiPageDescription> {
        let unseen = |tab: &ChoiceTab| {
            (tab.rows != *shown).then(|| UiPageDescription::List(self.list(tab.rows.clone())))
        };
        self.tabs.iter().filter_map(unseen).collect()
    }

    /// The list of some of the picker's rows, each row's target counting from the picker's first by its place among
    /// all the rows, the cursor and the current choice marked where they stand among them.
    fn list(&self, rows: Range<usize>) -> UiListDescription {
        let first =
            UiTargetRange::PickerRows.first() + u32::try_from(rows.start).unwrap_or_default();
        let cells = self.rows.get(rows.clone()).unwrap_or_default().to_vec();
        let list = UiListDescription::of_rows(cells, first);
        let in_list = |row: usize| row.checked_sub(rows.start).and_then(|at| list.row_target(at));
        let (cursor, chosen) = (in_list(self.cursor), self.current.and_then(in_list));
        UiListDescription { cursor, chosen, ..list }
    }

    /// The rows the picker shows: the cursor's tab's, else every row.
    fn shown_rows(&self) -> Range<usize> {
        let tab = self.tabs.iter().find(|tab| tab.rows.contains(&self.cursor));
        tab.map_or(0..self.rows.len(), |tab| tab.rows.clone())
    }

    /// Move the cursor a row up or down within the rows shown, stopping at either end; where the rows stand in tabs,
    /// show another tab as Help's keys do, the cursor on its first row; false for any other key.
    pub fn move_cursor(&mut self, key: Key) -> bool {
        let shown = self.shown_rows();
        let at = self.tabs.iter().position(|tab| tab.rows == shown).unwrap_or_default();
        if let Some(stepped) =
            stepped_tab(key, at, self.tabs.len()).and_then(|at| self.tabs.get(at))
        {
            self.cursor = stepped.rows.start;
            return true;
        }
        let moved = match key {
            Key::Up => self.cursor.checked_sub(1).filter(|above| shown.contains(above)),
            Key::Down => Some(self.cursor + 1).filter(|below| shown.contains(below)),
            _ => return false,
        };
        self.cursor = moved.unwrap_or(self.cursor);
        true
    }

    /// Show the tab a target stands for, the cursor on its first row; false where it stands for none.
    pub fn show_tab_at(&mut self, target: UiTargetId) -> bool {
        let Some(tab) = dialog_tab_at(target).and_then(|at| self.tabs.get(at)) else {
            return false;
        };
        self.cursor = tab.rows.start;
        true
    }

    /// The row a target of the picker's list stands for.
    pub fn row_of(&self, target: UiTargetId) -> Option<usize> {
        let row = usize::try_from(target.0.checked_sub(UiTargetRange::PickerRows.first())?).ok()?;
        (row < self.rows.len()).then_some(row)
    }
}

/// A field's choices as a picker's rows: each by its name, with what it does where told.
fn choice_rows(choices: &FieldPicker) -> Vec<Vec<String>> {
    let row = |choice: &PickerChoice| {
        [vec![choice.name.clone()], choice.description.iter().cloned().collect()].concat()
    };
    choices.choices.iter().map(row).collect()
}
