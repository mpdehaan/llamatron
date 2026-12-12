// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker open over the page: a subwindow listing what can be chosen, the current choice marked and the cursor on a
//! row; it chooses the sidebar's pattern group shown, or a choice field's value.

use crate::description::details::FieldChoices;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::keys::constants::{DOWN, UP};
use crate::sample_pages::constants::PICKER_FIRST_ROW;
use crate::window::cursor_place::FieldName;
use crate::window::targets::TargetId;

/// What a picker chooses.
#[derive(Clone, Debug, PartialEq)]
pub enum PickerSubject {
    SidebarGroup,
    Field(FieldName),
}

/// A picker open: what it chooses, its title, its choices' rows of cells, the row of the current choice, and the row
/// its cursor is on, which starts on the current one.
#[derive(Clone, Debug, PartialEq)]
pub struct Picker {
    pub subject: PickerSubject,
    title: String,
    rows: Vec<Vec<String>>,
    current: usize,
    pub cursor: usize,
}

impl Picker {
    /// The picker of the sidebar's pattern groups, by their names, the one shown current.
    pub fn of_groups(title: &str, names: Vec<String>, shown: usize) -> Picker {
        let rows = names.into_iter().map(|name| vec![name]).collect();
        Picker::opened(PickerSubject::SidebarGroup, title, rows, shown)
    }

    /// The picker of a choice field's choices, titled by its label, each choice with what it does where told.
    pub fn of_field(name: FieldName, choices: &FieldChoices) -> Picker {
        let rows = choices
            .choices
            .iter()
            .map(|choice| {
                [vec![choice.name.clone()], choice.description.iter().cloned().collect()].concat()
            })
            .collect();
        let current = usize::try_from(choices.current).unwrap_or_default();
        let title = name.label.clone();
        Picker::opened(PickerSubject::Field(name), &title, rows, current)
    }

    fn opened(
        subject: PickerSubject,
        title: &str,
        rows: Vec<Vec<String>>,
        current: usize,
    ) -> Picker {
        Picker { subject, title: title.to_string(), rows, current, cursor: current }
    }

    /// The subwindow the picker shows: its title over the list of its choices.
    pub fn subwindow(&self) -> SubwindowDescription {
        let mut list = ListDescription::of_rows(self.rows.clone(), PICKER_FIRST_ROW);
        list.cursor = list.row_target(self.cursor);
        list.chosen = list.row_target(self.current);
        SubwindowDescription::Open {
            title: self.title.clone(),
            look: Box::new(PageDescription::List(list)),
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
