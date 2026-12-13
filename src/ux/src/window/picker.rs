// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker open over the page, listing what can be chosen, the current choice marked and the cursor on a row: a
//! dropdown under the thing it opened from, or a dialog over the glass with OK and Cancel under its list; it chooses
//! the sidebar's pattern group shown, a choice field's value, a song of the set or what to export.

use crate::description::button_bar::BarButton;
use crate::description::details::FieldChoices;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::subwindow::{DropdownAnchor, SubwindowDescription};
use crate::keys::constants::{DOWN, UP};
use crate::sample_pages::constants::PICKER_FIRST_ROW;
use crate::window::cursor_place::FieldName;
use crate::window::targets::TargetId;

/// What a picker chooses.
#[derive(Clone, Debug, PartialEq)]
pub enum PickerSubject {
    SidebarGroup,
    Field(FieldName),
    Songs,
    Exports,
}

/// How a picker stands: a dropdown under the thing it opened from, or a dialog over the glass with its title and the
/// buttons under its list.
#[derive(Clone, Debug, PartialEq)]
pub enum PickerFrame {
    Dropdown(DropdownAnchor),
    Dialog { title: &'static str, buttons: Vec<BarButton> },
}

/// A picker open: what it chooses, how it stands, its choices' rows of cells, the row of the current choice where one
/// is (none for Export's choices, where nothing is chosen yet), and the row its cursor is on, which starts on the
/// current one, else on the first.
#[derive(Clone, Debug, PartialEq)]
pub struct PickerState {
    pub subject: PickerSubject,
    frame: PickerFrame,
    rows: Vec<Vec<String>>,
    current: Option<usize>,
    pub cursor: usize,
}

impl PickerState {
    /// A picker of choices by their names alone.
    pub fn of_names(
        subject: PickerSubject,
        frame: PickerFrame,
        names: Vec<String>,
        current: Option<usize>,
    ) -> PickerState {
        let rows = names.into_iter().map(|name| vec![name]).collect();
        PickerState::opened(subject, frame, rows, current)
    }

    /// The picker of a choice field's choices, under the field, each choice with what it does where told.
    pub fn of_field(name: FieldName, anchor: TargetId, choices: &FieldChoices) -> PickerState {
        let rows = choices
            .choices
            .iter()
            .map(|choice| {
                [vec![choice.name.clone()], choice.description.iter().cloned().collect()].concat()
            })
            .collect();
        let current = usize::try_from(choices.current).unwrap_or_default();
        let frame = PickerFrame::Dropdown(DropdownAnchor::Target(anchor));
        PickerState::opened(PickerSubject::Field(name), frame, rows, Some(current))
    }

    fn opened(
        subject: PickerSubject,
        frame: PickerFrame,
        rows: Vec<Vec<String>>,
        current: Option<usize>,
    ) -> PickerState {
        PickerState { subject, frame, rows, current, cursor: current.unwrap_or_default() }
    }

    /// Whether the picker stands as a dialog over the glass.
    pub fn is_dialog(&self) -> bool {
        matches!(self.frame, PickerFrame::Dialog { .. })
    }

    /// The subwindow the picker shows: the list of its choices, under the thing it opened from or in its dialog.
    pub fn subwindow(&self) -> SubwindowDescription {
        let mut list = ListDescription::of_rows(self.rows.clone(), PICKER_FIRST_ROW);
        list.cursor = list.row_target(self.cursor);
        list.chosen = self.current.and_then(|current| list.row_target(current));
        match &self.frame {
            PickerFrame::Dropdown(anchor) => SubwindowDescription::dropdown(*anchor, list),
            PickerFrame::Dialog { title, buttons } => {
                SubwindowDescription::dialog(title, PageDescription::List(list), buttons.clone())
            }
        }
    }

    /// Move the cursor a row up or down, stopping at either end; false for any other key.
    pub fn move_cursor(&mut self, key: &str) -> bool {
        let moved = match key {
            UP => self.cursor.checked_sub(1),
            DOWN => Some(self.cursor + 1).filter(|below| *below < self.rows.len()),
            _ => return false,
        };
        self.cursor = moved.unwrap_or(self.cursor);
        true
    }

    /// The row a target of the picker's list stands for.
    pub fn row_of(&self, target: TargetId) -> Option<usize> {
        let row = usize::try_from(target.0.checked_sub(PICKER_FIRST_ROW)?).ok()?;
        (row < self.rows.len()).then_some(row)
    }
}
