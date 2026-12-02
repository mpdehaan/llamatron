// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields a settings page is made of: a Field is a label, the text of its value, and what
//! [ and ], ENTER and Bksp do there. A field's kind says what most settings are, and works out what a key makes of it: a page
//! is handed that as an Edit to store, so that a setting's behavior is said once, in its kind.

mod event_handlers;
mod keys;
mod kinds;
mod steps;

use llamatron_model::file::data::Data;
use llamatron_strings::legends;

pub(crate) use self::keys::{KeysAt, SlotKeys};
pub use self::kinds::{ButtonFace, ChoiceField, NumberField};
pub use self::steps::{stepped, EndBehavior, Steps};
use crate::dialogs::MessageDialog;
use crate::fields::controls::cells::CellsControl;
use crate::fields::controls::Control;
use crate::fields::handlers::Handlers;
use crate::fields::question::KeyOutcome;
use crate::keybindings::ValueField as ValueKeys;
use crate::keys::shown::KeyItem;
use crate::page_core::app::App;
use crate::widgets::controls::button::Button;

/// What a key did to a field, for its page to store or act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Toggle(bool),
    Number(i64),
    Choice(String),
    Text(String),
    /// The setting left out, Bksp's.
    Clear,
    /// A custom field's [ or ] , by its direction.
    Adjust(i64),
    /// A custom field's or a button's ENTER, or a name's rename.
    Enter,
    /// The values picked together in a picker of several, in its options' order.
    Picked(Vec<String>),
}

/// Why ENTER on a control asks nothing, told in a dialog: its title, and the line under it saying what to do.
#[derive(Clone, Copy)]
pub struct Explanation {
    pub title: &'static str,
    pub line: &'static str,
}

impl Explanation {
    /// Show the dialog explaining it.
    pub(crate) fn show(&self, app: &mut App) {
        let lines = vec![self.line.to_string()];
        app.show_dialog(Box::new(MessageDialog::new(self.title, lines)));
    }
}

/// What ENTER does on a field: opens a picker, which the field shows by a mark after its value, or anything else, by
/// what the legend calls it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Enter {
    OpensPicker,
    Does(String),
}

impl Enter {
    /// ENTER doing what a legend's word says.
    pub(crate) fn with_legend(what: &str) -> Option<Enter> {
        Some(Enter::Does(what.to_string()))
    }

    /// What the legend says ENTER does.
    pub(crate) fn legend_word(&self) -> &str {
        match self {
            Enter::OpensPicker => legends::What::CHOOSE,
            Enter::Does(what) => what,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Field {
    pub label: String,
    pub label_override: Option<String>,
    value: String,
    /// What the field's row is: how it is drawn and what its keys make of it.
    pub(crate) control: Box<dyn Control>,
    /// What ENTER does on the field, or None where it does nothing.
    pub(crate) enter: Option<Enter>,
    /// What Bksp gives back, as the legend says it, or None where Bksp does nothing.
    pub(crate) clear: Option<String>,
    pub cells: Vec<Field>,
    /// The setting the field writes, where its page stores it by name, as a drift's cells do.
    pub writes: Option<String>,
    /// What the control does on each of its events.
    pub(crate) handlers: Handlers,
}

impl Field {
    /// A field of a control, with a label and a value, that no key does anything to yet.
    fn plain(label: &str, value: &str, control: Box<dyn Control>) -> Field {
        Field {
            label: label.to_string(),
            label_override: None,
            value: value.to_string(),
            control,
            enter: None,
            clear: None,
            cells: Vec::new(),
            writes: None,
            handlers: Handlers::default(),
        }
    }

    /// The field stepped with [ and ] and never typed, ENTER doing nothing on it.
    pub fn steps_only(mut self) -> Field {
        self.enter = None;
        self
    }

    /// A row of cells whose cell under the cursor [ and ] step, as a drift's two versions of a value.
    pub fn with_steppable_cells(mut self) -> Field {
        let stepped = true;
        self.control = Box::new(CellsControl { stepped });
        self
    }

    /// The field with a control of its page's own, as the Draws page's strip of slots is.
    pub(crate) fn with_control(mut self, control: impl Control + 'static) -> Field {
        self.control = Box::new(control);
        self
    }

    /// What the row says it does, shown under its table while the cursor is on it, where it says anything.
    pub(crate) fn remark(&self) -> Option<&str> {
        self.control.remark()
    }

    /// The button the field is, where it is one.
    pub(crate) fn as_button(&self) -> Option<Button> {
        self.control.as_button(self)
    }

    /// The field's place in a list of names among the settings, where it is one of the list's names.
    pub(crate) fn list_index(&self) -> Option<usize> {
        self.control.list_index()
    }

    /// Whether the field is the last row of a list among the settings.
    pub(crate) fn is_last_in_list(&self) -> bool {
        self.control.is_last_in_list()
    }

    /// Whether the field is a row of a table of settings.
    pub fn is_table_row(&self) -> bool {
        self.control.is_table_row()
    }

    pub fn with_clear(mut self, what: &str) -> Field {
        self.clear = Some(what.to_string());
        self
    }

    pub fn with_enter(mut self, what: &str) -> Field {
        self.enter = Enter::with_legend(what);
        self
    }

    /// The field with ENTER opening a picker.
    pub fn with_picker(mut self) -> Field {
        self.enter = Some(Enter::OpensPicker);
        self
    }

    /// Whether ENTER opens a picker on the field, which it shows by a mark after its value.
    pub(crate) fn opens_picker(&self) -> bool {
        self.enter == Some(Enter::OpensPicker)
    }

    /// The field with the names its picker shows for its choices, where they are not the choices themselves; a field
    /// that is no choice is left as it is.
    pub fn with_choice_labels(mut self, names: Vec<String>) -> Field {
        self.control.set_choice_labels(names);
        self
    }

    /// The field stepped with [ and ], where its control is one a page makes step, as a custom field's is.
    pub fn with_adjust(mut self) -> Field {
        self.control.set_steppable();
        self
    }

    pub fn for_setting(mut self, setting: &str) -> Field {
        self.writes = Some(setting.to_string());
        self
    }

    /// The value an edit of a field that names its setting writes, None taking the setting out of the file, or None where
    /// the edit writes nothing so: a number or a toggle as it is, a choice as its text but the first choice, which stands for
    /// the setting left out.
    pub fn value_to_store(&self, edit: &Edit) -> Option<Option<Data>> {
        self.control.value_to_store(edit)
    }

    /// The choices the field steps through, where it is a choice.
    pub fn choices(&self) -> Vec<String> {
        self.control.choices()
    }

    /// The names the field's picker shows for its choices, where they are not the choices themselves.
    pub fn choice_labels(&self) -> Vec<String> {
        self.control.choice_labels()
    }

    pub fn with_label_override(mut self, label: &str) -> Field {
        self.label_override = Some(label.to_string());
        self
    }

    pub fn is_button(&self) -> bool {
        self.control.is_button()
    }

    pub fn is_heading(&self) -> bool {
        self.control.is_heading()
    }

    /// Whether the field is its owner's name, which ENTER renames.
    pub fn is_name(&self) -> bool {
        self.control.is_name()
    }

    /// Whether the field is a heading whose section is open until closed.
    pub fn is_open_by_default(&self) -> bool {
        self.control.is_open_by_default()
    }

    /// Whether the field is a heading with a blank line above it wherever it stands.
    pub(crate) fn has_gap_above(&self) -> bool {
        self.control.has_gap_above()
    }

    pub fn is_tab_row(&self) -> bool {
        self.control.is_tab_row()
    }

    pub fn is_cells(&self) -> bool {
        !self.cells.is_empty() || self.control.is_cells()
    }

    pub fn is_toggle(&self) -> bool {
        self.control.space_toggles()
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    /// The field shown at least as wide as width, so that a column of cells of different widths lines up.
    pub fn padded_to(mut self, width: usize) -> Field {
        self.value = format!("{:<width$}", self.value);
        self
    }

    /// Which of the lines the field draws holds the cursor.
    pub fn cursor_line(&self) -> usize {
        self.control.cursor_line()
    }

    /// Whether a blank line may follow the field.
    pub fn allows_gap_below(&self) -> bool {
        self.control.allows_gap_below()
    }

    /// The label as drawn: its shown label where it has one, and a heading's after its open or closed mark.
    pub fn display_label(&self, open: bool) -> String {
        self.control.label(self, open)
    }

    /// What [ or ] makes of the field: its widget's step, or the page's own where it has none.
    pub fn step_edit(&self, offset: i64) -> Edit {
        self.control.step_edit(offset)
    }

    /// What ENTER (or Space on a toggle) makes of the field: its widget's answer, a number's prompt titled by the
    /// field's own title where it has one.
    pub fn enter_outcome(&self) -> KeyOutcome {
        self.control.enter_outcome(self)
    }

    /// What Bksp makes of the field.
    pub fn clear_edit(&self) -> Edit {
        self.control.clear_edit()
    }

    /// What a value field's key makes of the field, by its binding: [ and ] step it, ENTER, or Space on a toggle, types,
    /// chooses or turns it over, and Bksp gives it back; any other key is none of the field's.
    pub fn press_outcome(&self, item: &KeyItem) -> Option<KeyOutcome> {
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
