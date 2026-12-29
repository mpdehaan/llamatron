// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt's picker described over the page, listing its choices, the current one marked where the prompt marks it
//! and the cursor on the prompt's row: a dropdown under the thing it opened from, or a dialog over the glass with OK and
//! Cancel under its list, its rows in tabs where the prompt's choice is in tabs (Manipulate's).

use std::ops::Range;

use llamatron_model::commands::bars::DIALOG_BUTTONS;
use llamatron_model::commands::dialog::ChoiceTab;
use llamatron_model::fields::picker::{FieldPicker, PickerChoice};
use llamatron_session::open_dialog::shown_rows;
use llamatron_session::picker_search::PickerSearch;
use llamatron_session::prompts::PromptState;
use llamatron_strings::text::window::MSG_WINDOW_FILTER_PLACEHOLDER;

use crate::description::button_bar::{enabled_buttons, UiBarButton};
use crate::description::details::UiTabLabel;
use crate::description::list::{UiListDescription, UiRowTint};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{
    UiDropdownAnchor, UiDropdownFoot, UiSearchLine, UiSubwindowDescription, UiSubwindowStyle,
};
use crate::looks::details::cells;
use crate::subwindows::dialog_tab;
use crate::window::targets::{UiTargetId, UiTargetRange};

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

/// A picker described: how it stands, the title over its list where it has one, its choices' rows of cells with the
/// heading each stands under, its text at the foot and whether it can be taken, the row of the current choice where one is marked, the row its cursor is on, and the tabs its rows stand in, none where they stand
/// in one list; the tab shown is the cursor's.
#[derive(Clone, Debug, PartialEq)]
pub struct UiPicker {
    frame: UiPickerFrame,
    title: Option<String>,
    rows: Vec<Vec<String>>,
    headings: Vec<Option<&'static str>>,
    footnotes: Vec<Option<String>>,
    available: Vec<bool>,
    current: Option<usize>,
    cursor: usize,
    tabs: Vec<ChoiceTab>,
    search: Option<PickerSearch>,
}

impl UiPicker {
    /// The prompt's choices in a frame, each by its name with what it does where told, its cursor, mark and tabs the
    /// prompt's.
    pub fn new(frame: UiPickerFrame, choices: &FieldPicker, prompt: &PromptState) -> UiPicker {
        let row = |choice: &PickerChoice| {
            [vec![choice.name.clone()], choice.description.iter().cloned().collect()].concat()
        };
        UiPicker {
            frame,
            title: choices.title.clone(),
            rows: choices.choices.iter().map(row).collect(),
            headings: choices.choices.iter().map(|choice| choice.heading).collect(),
            footnotes: choices.choices.iter().map(|choice| choice.footnote.clone()).collect(),
            available: choices.choices.iter().map(|choice| choice.is_available).collect(),
            current: prompt.marks_current().then_some(choices.current),
            cursor: prompt.cursor(choices),
            tabs: prompt.dialog().choice_tabs().to_vec(),
            search: None,
        }
    }

    /// The picker narrowed to the choices its search finds, where typing searches it.
    pub fn searched_by(self, search: Option<&PickerSearch>) -> UiPicker {
        UiPicker { search: search.cloned(), ..self }
    }

    /// The subwindow the picker shows: the list of its choices, under the thing it opened from or in its dialog; where
    /// its rows stand in tabs, the tabs over the list of the cursor's tab, the other tabs' lists drawn unseen under it,
    /// so that choosing a tab never changes the dialog's size.
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let shown = shown_rows(&self.tabs, self.cursor, self.rows.len());
        let (list, search) = self.narrowed(self.list(shown.clone()));
        let subwindow = match &self.frame {
            UiPickerFrame::Dropdown(anchor) => UiSubwindowDescription::dropdown(*anchor, list)
                .with_words(self.title.clone(), self.foot()),
            UiPickerFrame::Dialog { title, buttons } => UiSubwindowDescription::dialog(
                title,
                UiSubwindowStyle::Plain,
                UiPageDescription::List(list),
                buttons.clone(),
            ),
        }
        .with_search(search);
        if self.tabs.is_empty() {
            return subwindow;
        }
        subwindow.with_tabs(self.tab_labels(&shown), self.unseen_lists(&shown))
    }

    /// The text at the foot for the choice the cursor is on, blank where it has none; None where no choice has one.
    fn foot(&self) -> Option<UiDropdownFoot> {
        let widest_cells = self.footnotes.iter().flatten().map(|text| cells(text)).max()?;
        let text = self.footnotes.get(self.cursor).cloned().flatten().unwrap_or_default();
        Some(UiDropdownFoot { text, widest_cells })
    }

    /// A list with the rows the search finds alone, each with the target it had, with the line the search is typed on;
    /// the whole list and no line where typing does not search the picker. Each group of the rows shown stands under its
    /// heading.
    fn narrowed(&self, mut list: UiListDescription) -> (UiListDescription, Option<UiSearchLine>) {
        let every = self.head(&mut list);
        let Some(search) = &self.search else { return (list, None) };
        list.rows.retain(|row| search.finds(row.name()));
        let left = self.head(&mut list);
        let shown = |target: &UiTargetId| list.rows.iter().any(|row| row.target == *target);
        let (cursor, chosen) = (list.cursor.filter(shown), list.chosen.filter(shown));
        let line = UiSearchLine {
            text: search.text().to_string(),
            placeholder: MSG_WINDOW_FILTER_PLACEHOLDER.to_string(),
            hidden_rows: u32::try_from(every - left).unwrap_or(u32::MAX),
        };
        (UiListDescription { cursor, chosen, ..list }, Some(line))
    }

    /// Puts over each of a list's rows that begins a group its group's heading, and none over any other; the lines the
    /// rows and their headings then take.
    fn head(&self, list: &mut UiListDescription) -> usize {
        let mut above = None;
        let mut headings = 0;
        for row in &mut list.rows {
            let place = picker_row_at(row.target, self.headings.len());
            let heading = place.and_then(|place| self.headings[place]);
            row.heading = heading.filter(|_| heading != above).map(str::to_string);
            headings += usize::from(row.heading.is_some());
            above = heading;
        }
        list.rows.len() + headings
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
    /// all the rows, the cursor and the current choice marked where they stand among them, and each choice that cannot be
    /// taken tinted.
    fn list(&self, rows: Range<usize>) -> UiListDescription {
        let first =
            UiTargetRange::PickerRows.first() + u32::try_from(rows.start).unwrap_or_default();
        let cells = self.rows.get(rows.clone()).unwrap_or_default().to_vec();
        let mut list = UiListDescription::of_rows(cells, first);
        for (row, is_available) in list.rows.iter_mut().zip(&self.available[rows.clone()]) {
            row.tint = (!is_available).then_some(UiRowTint::Unavailable);
        }
        let in_list = |row: usize| row.checked_sub(rows.start).and_then(|at| list.row_target(at));
        let (cursor, chosen) = (in_list(self.cursor), self.current.and_then(in_list));
        UiListDescription { cursor, chosen, ..list }
    }
}

/// The row of a picker of so many rows a target of its list stands for.
pub fn picker_row_at(target: UiTargetId, count: usize) -> Option<usize> {
    UiTargetRange::PickerRows.place_of(target).filter(|row| *row < count)
}
