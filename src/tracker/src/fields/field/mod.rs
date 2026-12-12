// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a settings page, with a label, a value and keys.

mod event_handlers;
mod keys;
mod kinds;
mod steps;

use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_strings::legends;

pub(crate) use self::keys::{KeyContext, SlotKeys};
pub(crate) use self::kinds::{ButtonFace, ChoiceField, ChosenName, NumberField};
pub(crate) use self::steps::{stepped, ChoiceStepper, EndBehavior};
use crate::dialogs::MessageDialog;
use crate::fields::controls::FieldControl;
use crate::fields::handlers::Handlers;
use crate::fields::question::KeyOutcome;
use crate::keybindings::ValueField as ValueKeys;
use crate::keys::shown::KeyItem;
use crate::prelude::*;
use crate::widgets::controls::button::Button;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Edit {
    Toggle(bool),
    Number(i64),
    Choice(String),
    Text(String),
    Clear,
    Adjust(i64),
    Enter,
    Picked(Vec<String>),
}

impl Edit {
    /// The number a stepped or typed edit gives, a typed text read by the kind of number the field holds; None for any
    /// other edit, or a text the kind refuses, the refusal said on the status line.
    pub(crate) fn read_number(&self, app: &mut App, kind: WholeKind) -> Option<i64> {
        match self {
            Edit::Number(number) => Some(*number),
            Edit::Text(text) => app.taken(kind.typed(text)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Explanation {
    pub(crate) title: &'static str,
    pub(crate) line: &'static str,
}

impl Explanation {
    pub(crate) fn show(&self, app: &mut App) {
        let lines = vec![self.line.to_string()];
        app.show_dialog(Box::new(MessageDialog::new(self.title, lines)));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EnterAction {
    OpensPicker,
    Does(String),
}

impl EnterAction {
    pub(crate) fn with_legend(what: &str) -> Option<EnterAction> {
        Some(EnterAction::Does(what.to_string()))
    }

    pub(crate) fn legend_word(&self) -> &str {
        match self {
            EnterAction::OpensPicker => legends::LegendWord::CHOOSE,
            EnterAction::Does(what) => what,
        }
    }
}

/// What `Bksp` does to a field, which its legend says in one word, never the value it gives: puts the setting back to
/// its default or its value from above, empties it, or removes an item from a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Clearing {
    Reset,
    Clear,
    Remove,
}

impl Clearing {
    /// The word the legend says beside `Bksp`.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Clearing::Reset => legends::LegendWord::RESET,
            Clearing::Clear => legends::LegendWord::CLEAR,
            Clearing::Remove => legends::LegendWord::REMOVE,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Field {
    pub(crate) label: String,
    pub(crate) label_override: Option<String>,
    value: String,
    pub(crate) control: Box<dyn FieldControl>,
    pub(crate) clear: Option<Clearing>,
    pub(crate) handlers: Handlers,
    /// Whether a blank line stands above it in its column, setting it apart from the fields before it.
    pub(crate) gap_above: bool,
    /// What the tab box's bottom edge says while the cursor is on the field, such as a range to keep within.
    remark: Option<String>,
}

impl Field {
    pub(crate) fn remark(&self) -> Option<&str> {
        self.remark.as_deref().or_else(|| self.control.remark())
    }

    /// The field, its tab box's bottom edge saying a remark while the cursor is on it.
    pub(crate) fn with_remark(mut self, remark: &str) -> Field {
        self.remark = Some(remark.to_string());
        self
    }

    pub(crate) fn as_button(&self) -> Option<Button> {
        self.control.as_button(self)
    }

    pub(crate) fn list_index(&self) -> Option<usize> {
        self.control.list_index()
    }

    pub(crate) fn is_last_in_list(&self) -> bool {
        self.control.is_last_in_list()
    }

    pub(crate) fn is_table_row(&self) -> bool {
        self.control.is_table_row()
    }

    pub(crate) fn with_clear(mut self, clearing: Clearing) -> Field {
        self.clear = Some(clearing);
        self
    }

    /// The field with a blank line above it in its column.
    pub(crate) fn with_gap_above(mut self) -> Field {
        self.gap_above = true;
        self
    }

    pub(crate) fn opens_picker(&self) -> bool {
        self.control.enter() == Some(EnterAction::OpensPicker)
    }

    #[cfg(test)]
    pub(crate) fn choices(&self) -> Vec<String> {
        self.control.choices()
    }

    pub(crate) fn choice_labels(&self) -> Vec<String> {
        self.control.choice_labels()
    }

    pub(crate) fn with_label_override(mut self, label: &str) -> Field {
        self.label_override = Some(label.to_string());
        self
    }

    pub(crate) fn is_button(&self) -> bool {
        self.control.is_button()
    }

    pub(crate) fn is_heading(&self) -> bool {
        self.control.is_heading()
    }

    pub(crate) fn is_name(&self) -> bool {
        self.control.is_name()
    }

    pub(crate) fn is_open_by_default(&self) -> bool {
        self.control.is_open_by_default()
    }

    pub(crate) fn has_gap_above(&self) -> bool {
        self.control.has_gap_above()
    }

    pub(crate) fn is_cells(&self) -> bool {
        self.control.is_cells()
    }

    pub(crate) fn cells(&self) -> &[Field] {
        self.control.cells()
    }

    pub(crate) fn is_tree_node(&self) -> bool {
        self.control.is_tree_node()
    }

    pub(crate) fn is_chosen_node(&self) -> bool {
        self.control.is_chosen_node()
    }

    pub(crate) fn value(&self) -> &str {
        &self.value
    }

    pub(crate) fn pad_value(mut self, width: usize) -> Field {
        self.value = format!("{:<width$}", self.value);
        self
    }

    pub(crate) fn cursor_line(&self) -> usize {
        self.control.cursor_line()
    }

    pub(crate) fn allows_gap_below(&self) -> bool {
        self.control.allows_gap_below()
    }

    pub(crate) fn display_label(&self) -> String {
        self.control.label(self)
    }

    pub(crate) fn step_edit(&self, offset: i64) -> Edit {
        self.control.step_edit(offset)
    }

    /// The edit of a step key that is held down, or None for another key.
    pub(crate) fn held_edit(&self, item: &KeyItem) -> Option<Edit> {
        let (up, down) = (1, -1);
        if item.is(&ValueKeys::MORE) {
            return Some(self.control.held_step_edit(up));
        }
        if item.is(&ValueKeys::LESS) {
            return Some(self.control.held_step_edit(down));
        }
        None
    }

    pub(crate) fn enter_outcome(&self) -> KeyOutcome {
        self.control.enter_outcome(self)
    }

    pub(crate) fn clear_edit(&self) -> Edit {
        self.control.clear_edit()
    }

    pub(crate) fn press_outcome(&self, item: &KeyItem) -> Option<KeyOutcome> {
        let step_up = 1;
        let step_down = -1;
        if item.is(&ValueKeys::MORE) {
            return Some(KeyOutcome::Edit(self.step_edit(step_up)));
        }
        if item.is(&ValueKeys::LESS) {
            return Some(KeyOutcome::Edit(self.step_edit(step_down)));
        }
        if item.is(&ValueKeys::TOGGLE) || item.is(&ValueKeys::ENTER) {
            return Some(self.enter_outcome());
        }
        if item.is(&ValueKeys::CLEAR) {
            return Some(KeyOutcome::Edit(self.clear_edit()));
        }
        None
    }
}

#[cfg(test)]
mod tests;
