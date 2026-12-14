// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A picker open over the page, listing what can be chosen, the current choice marked and the cursor on a row: a
//! dropdown under the thing it opened from, or a dialog over the glass with OK and Cancel under its list; it chooses
//! the sidebar's pattern group shown, a choice field's value, a song of the set, what to export, the kind of a new
//! generator, or a pattern's group.

use llamatron_session::document::addresses::GeneratorOwner;

use crate::actions::bars::DIALOG_BUTTONS;
use crate::actions::UiActionStanding;
use crate::description::button_bar::UiBarButton;
use crate::description::details::UiFieldChoices;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::keys::constants::{DOWN, UP};
use crate::window::cursor_place::UiFieldName;
use crate::window::questions::UiQuestion;
use crate::window::targets::UiTargetId;

/// The first of a picker's rows' targets, past the sidebar's.
const PICKER_FIRST_ROW: u32 = 21000;

/// What a picker chooses.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPickerSubject {
    SidebarGroup,
    Field(UiFieldName),
    Songs,
    Exports,
    GeneratorKind,
    PatternGroup(String),
    Question(UiQuestion),
    /// A generator or a chain for a track, a scene or a clip to list, by its name in the picker's order.
    ListedGenerator(GeneratorOwner, Vec<String>),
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
        let ids = DIALOG_BUTTONS.iter().copied().flatten();
        let buttons = ids.filter_map(|id| UiBarButton::of(*id, UiActionStanding::Applies));
        UiPickerFrame::Dialog { title: title.to_string(), buttons: buttons.collect() }
    }
}

/// A picker open: what it chooses, how it stands, its choices' rows of cells, the row of the current choice where one
/// is (none for Export's choices, where nothing is chosen yet), and the row its cursor is on, which starts on the
/// current one, else on the first.
#[derive(Clone, Debug, PartialEq)]
pub struct UiPicker {
    pub subject: UiPickerSubject,
    frame: UiPickerFrame,
    rows: Vec<Vec<String>>,
    current: Option<usize>,
    pub cursor: usize,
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
    pub fn of_field(name: UiFieldName, anchor: UiTargetId, choices: &UiFieldChoices) -> UiPicker {
        let rows = choices
            .choices
            .iter()
            .map(|choice| {
                [vec![choice.name.clone()], choice.description.iter().cloned().collect()].concat()
            })
            .collect();
        let current = usize::try_from(choices.current).unwrap_or_default();
        let frame = UiPickerFrame::Dropdown(UiDropdownAnchor::Target(anchor));
        UiPicker::opened(UiPickerSubject::Field(name), frame, rows, Some(current))
    }

    /// A picker asking an edit's question, as a dialog over the glass titled with it, OK and Cancel under its list, its
    /// cursor on a row.
    pub fn asking(
        subject: UiPickerSubject,
        title: &str,
        rows: Vec<Vec<String>>,
        cursor: usize,
    ) -> UiPicker {
        UiPicker { cursor, ..UiPicker::opened(subject, UiPickerFrame::dialog(title), rows, None) }
    }

    fn opened(
        subject: UiPickerSubject,
        frame: UiPickerFrame,
        rows: Vec<Vec<String>>,
        current: Option<usize>,
    ) -> UiPicker {
        UiPicker { subject, frame, rows, current, cursor: current.unwrap_or_default() }
    }

    /// Whether the picker stands as a dialog over the glass.
    pub fn is_dialog(&self) -> bool {
        matches!(self.frame, UiPickerFrame::Dialog { .. })
    }

    /// The subwindow the picker shows: the list of its choices, under the thing it opened from or in its dialog.
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let mut list = UiListDescription::of_rows(self.rows.clone(), PICKER_FIRST_ROW);
        list.cursor = list.row_target(self.cursor);
        list.chosen = self.current.and_then(|current| list.row_target(current));
        match &self.frame {
            UiPickerFrame::Dropdown(anchor) => UiSubwindowDescription::dropdown(*anchor, list),
            UiPickerFrame::Dialog { title, buttons } => UiSubwindowDescription::dialog(
                title,
                UiPageDescription::List(list),
                buttons.clone(),
            ),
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
    pub fn row_of(&self, target: UiTargetId) -> Option<usize> {
        let row = usize::try_from(target.0.checked_sub(PICKER_FIRST_ROW)?).ok()?;
        (row < self.rows.len()).then_some(row)
    }

    /// Whether the picker drops down from a target, such as the field it chooses for.
    pub fn is_anchored_at(&self, target: UiTargetId) -> bool {
        self.frame == UiPickerFrame::Dropdown(UiDropdownAnchor::Target(target))
    }
}
