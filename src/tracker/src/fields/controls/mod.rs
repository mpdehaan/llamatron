// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The controls a settings page's rows are: a toggle, a number, a choice, a line of text, a name, a button, a section's
//! heading, a row of cells, a table's row, the Draws strip, the row of tabs, and a plain row whose keys its page says.
//! Each is a type of its own, in a file of its own, under the one Control trait: it draws its row, tells the page what
//! it needs to place the cursor and space the rows, and says what each key makes of it, so that nothing asks a row
//! which kind it is. The tab box that holds rows is a widget of its own.

pub(crate) mod button;
pub(crate) mod cells;
pub mod choice;
pub(crate) mod heading;
pub(crate) mod listed;
pub(crate) mod name;
pub mod number;
pub(crate) mod plain;
pub(crate) mod strip;
pub(crate) mod tab_row;
pub(crate) mod table_row;
pub mod text;
pub mod toggle;

use std::fmt::Debug;

use llamatron_model::file::data::Data;

use crate::fields::controls::number::Strides;
use crate::fields::field::{Edit, Field, KeysAt, SlotKeys};
use crate::fields::question::KeyOutcome;
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;
use crate::screen::drawing::{Style, SPACE};
use crate::screen::text::Text;
use crate::widgets::controls::button::Button;
use crate::widgets::controls::setting::{Settable, SettingLine};

/// The space between a table's cells, and after its rows' labels: its cells carry no padding of their own, so that a
/// table of five pickers, such as the Mod Matrix's lanes, fits a box at 80 columns.
pub(crate) const TABLE_CELL_GAP: &str = SPACE;

/// What drawing a field asks of its page: the cell the cursor is on in a row of cells, and whether a heading is open.
pub struct DrawOptions<'a> {
    pub cell: usize,
    pub open: &'a dyn Fn(&Field) -> bool,
}

/// Where a field is drawn: whether the cursor is on it, how wide its label column is, and how wide it may be.
#[derive(Clone, Copy)]
pub struct RowDrawing {
    pub is_selected: bool,
    pub label_width: usize,
    pub width: usize,
}

/// What a row of a settings page is: how it is drawn, what its page needs to know of it to place the cursor and to
/// space the rows, and what each key makes of it. What a control leaves unsaid is a plain setting's: drawn as its label
/// and value on one line, its keys' meaning left to its page.
pub(crate) trait Control: Debug {
    /// A copy of the control, for a copy of its field.
    fn cloned(&self) -> Box<dyn Control>;

    /// The lines the row is drawn as in its place.
    fn lines(&self, row: &Field, _looks: &DrawOptions<'_>, place: RowDrawing) -> Vec<Text> {
        setting_lines(row, place)
    }

    /// Which of the lines the row draws holds the cursor.
    fn cursor_line(&self) -> usize {
        0
    }

    /// Whether a blank line may follow the row.
    fn allows_gap_below(&self) -> bool {
        true
    }

    /// The row's label as drawn: its shown label where it has one, else its label.
    fn label(&self, row: &Field) -> String {
        let shown = row.label_override.clone();
        shown.unwrap_or_else(|| row.label.clone())
    }

    /// Whether the row is cells side by side, even where it holds none.
    fn is_cells(&self) -> bool {
        false
    }

    /// Whether the row is a row of a table of settings.
    fn is_table_row(&self) -> bool {
        false
    }

    /// Whether the row is the row of tabs.
    fn is_tab_row(&self) -> bool {
        false
    }

    /// Whether the row is a button, which ENTER presses.
    fn is_button(&self) -> bool {
        false
    }

    /// Whether the row is a section's heading.
    fn is_heading(&self) -> bool {
        false
    }

    /// Whether the row is its owner's name, which ENTER renames.
    fn is_name(&self) -> bool {
        false
    }

    /// Whether Space turns the row over as ENTER does, as a toggle or a heading.
    fn space_toggles(&self) -> bool {
        false
    }

    /// Whether the row is a heading whose section is open until closed.
    fn is_open_by_default(&self) -> bool {
        false
    }

    /// Whether the row is a heading with a blank line above it wherever it stands, not only where it is the first.
    fn has_gap_above(&self) -> bool {
        false
    }

    /// The keys the row offers while the cursor is on it: `[` and `]` where it steps.
    fn row_keys(&self, _row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        if self.is_steppable() {
            return vec![at.bind(&Keys::MORE), at.bind(&Keys::LESS)];
        }
        Vec::new()
    }

    /// The key that enters the control: ENTER saying what it does there.
    fn enter_key(&self, what: &str, at: &KeysAt) -> KeyItem {
        at.bind(&Keys::ENTER).saying(what)
    }

    /// The keys of the value under the cursor: the key that enters it where ENTER does something there, and Bksp
    /// saying what it gives back where it gives something back.
    fn value_keys(&self, row: &Field, at: &KeysAt) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        if let Some(enter) = &row.enter {
            keys.push(self.enter_key(enter.legend_word(), at));
        }
        keys.extend(clear_key(row, at));
        keys
    }

    /// What a key makes of the control's row: what the keys of a value make, the page's own keys for a slot among
    /// them, or none where the key is none of the row's.
    fn key_outcome(
        &self,
        row: &Field,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        row.value_key_outcome(item, slot_keys)
    }

    /// What `[` or `]` makes of the control, by its signed count of steps.
    fn step_edit(&self, offset: i64) -> Edit {
        Edit::Adjust(offset)
    }

    /// What ENTER, or Space where it turns over, makes of the control.
    fn enter_outcome(&self, _row: &Field) -> KeyOutcome {
        KeyOutcome::Edit(Edit::Enter)
    }

    /// What Bksp makes of the control.
    fn clear_edit(&self) -> Edit {
        Edit::Clear
    }

    /// The edit pressing the control gives, where ENTER or Space presses it: a toggle's other way, a button's ENTER.
    fn press_edit(&self) -> Option<Edit> {
        None
    }

    /// The value an edit writes where the row names its setting, None taking the setting out of the file; or None
    /// where the edit writes nothing so.
    fn value_to_store(&self, edit: &Edit) -> Option<Option<Data>> {
        plain_value_to_store(edit)
    }

    /// What the row says it does, shown under its table while the cursor is on it, where it says anything.
    fn remark(&self) -> Option<&str> {
        None
    }

    /// The button the control is, where it is one.
    fn as_button(&self, _row: &Field) -> Option<Button> {
        None
    }

    /// The settings side by side in the row, where it is cells.
    fn cells(&self) -> &[Field] {
        &[]
    }

    /// Change each cell by a function, where the row is cells.
    fn map_cells(&mut self, _change: &dyn Fn(Field) -> Field) {}

    /// The row's place in a list of names among the settings, where it is one of the list's names.
    fn list_index(&self) -> Option<usize> {
        None
    }

    /// Whether the row is the last of a list among the settings, which leaves a blank line after it.
    fn is_last_in_list(&self) -> bool {
        false
    }

    /// The choices the control steps through, where it is a choice.
    fn choices(&self) -> Vec<String> {
        Vec::new()
    }

    /// Whether a choice is the one that leaves the control's setting out, so that choosing it is the control's clear.
    fn is_unset_choice(&self, _chosen: &str) -> bool {
        false
    }

    /// The names its picker shows for its choices, where they are not the choices themselves.
    fn choice_labels(&self) -> Vec<String> {
        Vec::new()
    }

    /// Give the control the names its picker shows for its choices; a control that is no choice is left as it is.
    fn set_choice_labels(&mut self, _names: Vec<String>) {}

    /// Whether `[` and `]` step the control.
    fn is_steppable(&self) -> bool {
        false
    }

    /// Make the control one `[` and `]` step, where its page says whether they do; any other is left as it is.
    fn set_steppable(&mut self) {}

    /// Give the control the strides `[` and `]` step it by; a control that is no number is left as it is.
    fn set_strides(&mut self, _strides: Strides) {}
}

impl Clone for Box<dyn Control> {
    fn clone(&self) -> Box<dyn Control> {
        self.cloned()
    }
}

/// The lines a field is drawn as in its place.
pub fn field_lines(field: &Field, looks: &DrawOptions<'_>, place: RowDrawing) -> Vec<Text> {
    field.control.lines(field, looks, place)
}

/// A setting's row: its label and its value on one line, the cursor's mark before it.
pub(crate) fn setting_lines(row: &Field, place: RowDrawing) -> Vec<Text> {
    let setting = SettingLine {
        label: row.display_label(),
        label_width: place.label_width,
        value: row.value().to_string(),
        here: place.is_selected,
        chooses: row.opens_picker(),
        settable: Settable::Yes,
    };
    vec![setting.line()]
}

/// Bksp saying what the row says it gives back, where it gives something back.
pub(crate) fn clear_key(row: &Field, at: &KeysAt) -> Option<KeyItem> {
    let what = row.clear.as_deref()?;
    Some(at.bind(&Keys::CLEAR).saying(what))
}

/// The keys of a row of cells: Left and Right along it, and the keys that step the cell under the cursor, the page's
/// own for a slot or `[` and `]` where it has none.
pub(crate) fn cells_keys(cells: &[Field], at: &KeysAt) -> Vec<KeyItem> {
    let mut keys = vec![at.bind(&Keys::ALONG_CELLS)];
    let last = cells.len().saturating_sub(1);
    let cell = cells.get(at.cell.min(last));
    if cell.is_some_and(|cell| cell.control.is_steppable()) {
        let (less, more) = at.slot_keys.unwrap_or((&Keys::LESS, &Keys::MORE));
        keys.push(at.bind(more));
        keys.push(at.bind(less));
    }
    keys
}

/// Change each field of a row by a function, in their places.
pub(crate) fn map_each(fields: &mut Vec<Field>, change: &dyn Fn(Field) -> Field) {
    let taken = std::mem::take(fields);
    fields.extend(taken.into_iter().map(change));
}

/// What an edit writes whatever the control: a number or a toggle as it is, and Bksp the setting taken out of the file.
pub(crate) fn plain_value_to_store(edit: &Edit) -> Option<Option<Data>> {
    match edit {
        Edit::Number(number) => Some(Some(Data::whole(*number))),
        Edit::Toggle(on) => Some(Some(Data::Bool(*on))),
        Edit::Clear => Some(None),
        _ => None,
    }
}

/// A text with spaces after it up to a width.
pub(crate) fn pad_right(text: &str, width: usize) -> String {
    format!("{text:<width$}")
}

/// The cell of a row the cursor is on, the row's last where the page's cell is past its end; none where the cursor is
/// on another row.
pub(crate) fn cell_under_cursor(row: &Field, looks: &DrawOptions<'_>, here: bool) -> Option<usize> {
    let last = row.cells().len().saturating_sub(1);
    here.then_some(looks.cell.min(last))
}

/// How a cell's value is drawn: reversed under the cursor.
pub(crate) fn cell_style(under_cursor: bool) -> &'static str {
    if under_cursor {
        Style::REVERSE
    } else {
        Style::PLAIN
    }
}

/// How a row's label is drawn: bold where the cursor is on the row.
pub(crate) fn label_style(here: bool) -> &'static str {
    if here {
        Style::BOLD
    } else {
        Style::PLAIN
    }
}
