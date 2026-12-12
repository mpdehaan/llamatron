// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of rows on a settings page, and the trait they share.

pub(crate) mod button;
pub(crate) mod cells;
pub(crate) mod choice;
pub(crate) mod heading;
pub(crate) mod list_item;
pub(crate) mod listed;
pub(crate) mod name;
pub(crate) mod number;
pub(crate) mod plain;
pub(crate) mod strip;
pub(crate) mod tab_row;
pub(crate) mod table_row;
pub(crate) mod text;
pub(crate) mod toggle;
pub(crate) mod tree_node;

use std::fmt::Debug;

use llamatron_core::data::Data;

use crate::fields::field::{Edit, EnterAction, Field, KeyContext, SlotKeys};
use crate::fields::question::KeyOutcome;
use crate::keybindings::FieldPage as Keys;
use crate::keys::shown::KeyItem;
use crate::prelude::*;
use crate::screen::drawing::{Styles, SPACE};
use crate::widgets::controls::button::Button;
use crate::widgets::controls::setting::{Settable, SettingLine};

/// Cells have no padding of their own, so this is all that separates them.
pub(crate) const TABLE_CELL_GAP: &str = SPACE;

pub(crate) struct DrawOptions<'a> {
    pub(crate) cell: usize,
    pub(crate) open: &'a dyn Fn(&Field) -> bool,
}

#[derive(Clone, Copy)]
pub(crate) struct RowDrawing {
    pub(crate) is_selected: bool,
    pub(crate) label_width: usize,
    pub(crate) width: usize,
}

pub(crate) trait FieldControl: Debug {
    fn cloned(&self) -> Box<dyn FieldControl>;

    fn lines(&self, row: &Field, _options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        setting_lines(row, drawing)
    }

    fn cursor_line(&self) -> usize {
        0
    }

    fn allows_gap_below(&self) -> bool {
        true
    }

    fn label(&self, row: &Field) -> String {
        let label = row.label_override.clone();
        label.unwrap_or_else(|| row.label.clone())
    }

    fn is_cells(&self) -> bool {
        false
    }

    fn is_table_row(&self) -> bool {
        false
    }

    fn is_button(&self) -> bool {
        false
    }

    fn is_heading(&self) -> bool {
        false
    }

    fn is_name(&self) -> bool {
        false
    }

    fn is_open_by_default(&self) -> bool {
        false
    }

    fn has_gap_above(&self) -> bool {
        false
    }

    fn row_keys(&self, _row: &Field, context: &KeyContext) -> Vec<KeyItem> {
        if self.is_steppable() {
            return vec![context.bind(&Keys::MORE), context.bind(&Keys::LESS)];
        }
        Vec::new()
    }

    fn enter(&self) -> Option<EnterAction> {
        None
    }

    fn enter_key(&self, what: &str, context: &KeyContext) -> KeyItem {
        context.bind(&Keys::ENTER).saying(what)
    }

    fn value_keys(&self, row: &Field, context: &KeyContext) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        if let Some(enter) = self.enter() {
            keys.push(self.enter_key(enter.legend_word(), context));
        }
        keys.extend(clear_key(row, context));
        keys
    }

    fn key_outcome(
        &self,
        row: &Field,
        item: &KeyItem,
        slot_keys: Option<SlotKeys>,
    ) -> Option<KeyOutcome> {
        row.value_key_outcome(item, slot_keys)
    }

    fn step_edit(&self, offset: i64) -> Edit {
        Edit::Adjust(offset)
    }

    /// What a step does while its key is held down.
    fn held_step_edit(&self, offset: i64) -> Edit {
        self.step_edit(offset)
    }

    fn enter_outcome(&self, _row: &Field) -> KeyOutcome {
        KeyOutcome::Edit(Edit::Enter)
    }

    fn clear_edit(&self) -> Edit {
        Edit::Clear
    }

    fn press_edit(&self) -> Option<Edit> {
        None
    }

    /// The outer None means that nothing is stored. The inner None means that the setting is
    /// removed.
    fn value_to_store(&self, edit: &Edit) -> Option<Option<Data>> {
        plain_value_to_store(edit)
    }

    fn remark(&self) -> Option<&str> {
        None
    }

    fn as_button(&self, _row: &Field) -> Option<Button> {
        None
    }

    fn cells(&self) -> &[Field] {
        &[]
    }

    fn list_index(&self) -> Option<usize> {
        None
    }

    fn is_last_in_list(&self) -> bool {
        false
    }

    #[cfg(test)]
    fn choices(&self) -> Vec<String> {
        Vec::new()
    }

    fn is_unset_choice(&self, _chosen: &str) -> bool {
        false
    }

    fn choice_labels(&self) -> Vec<String> {
        Vec::new()
    }

    fn is_steppable(&self) -> bool {
        false
    }

    fn is_tree_node(&self) -> bool {
        false
    }

    /// Whether the row is the node of a tree whose panel stands beside the tree.
    fn is_chosen_node(&self) -> bool {
        false
    }
}

impl Clone for Box<dyn FieldControl> {
    fn clone(&self) -> Box<dyn FieldControl> {
        self.cloned()
    }
}

pub(crate) fn field_lines(
    field: &Field,
    options: &DrawOptions<'_>,
    drawing: RowDrawing,
) -> Vec<Text> {
    field.control.lines(field, options, drawing)
}

pub(crate) fn setting_lines(row: &Field, drawing: RowDrawing) -> Vec<Text> {
    let setting = SettingLine {
        label: row.display_label(),
        label_width: drawing.label_width,
        value: row.value().to_string(),
        has_cursor: drawing.is_selected,
        chooses: row.opens_picker(),
        settable: Settable::Yes,
    };
    vec![setting.line()]
}

pub(crate) fn clear_key(row: &Field, context: &KeyContext) -> Option<KeyItem> {
    Some(context.bind(&Keys::CLEAR).saying(row.clear?.word()))
}

pub(crate) fn cells_keys(cells: &[Field], context: &KeyContext) -> Vec<KeyItem> {
    let mut keys = vec![context.bind(&Keys::ALONG_CELLS)];
    let last = cells.len().saturating_sub(1);
    let cell = cells.get(context.cell.min(last));
    if cell.is_some_and(|cell| cell.control.is_steppable()) {
        let (less, more) = context.slot_keys.unwrap_or((&Keys::LESS, &Keys::MORE));
        keys.push(context.bind(more));
        keys.push(context.bind(less));
    }
    keys
}

pub(crate) fn plain_value_to_store(edit: &Edit) -> Option<Option<Data>> {
    match edit {
        Edit::Number(number) => Some(Some(Data::whole(*number))),
        Edit::Toggle(on) => Some(Some(Data::Bool(*on))),
        Edit::Clear => Some(None),
        _ => None,
    }
}

pub(crate) fn pad_right(text: &str, width: usize) -> String {
    format!("{text:<width$}")
}

pub(crate) fn cell_under_cursor(
    row: &Field,
    options: &DrawOptions<'_>,
    has_cursor: bool,
) -> Option<usize> {
    let last = row.cells().len().saturating_sub(1);
    has_cursor.then_some(options.cell.min(last))
}

pub(crate) fn cell_style(under_cursor: bool) -> &'static str {
    if under_cursor {
        Styles::REVERSE
    } else {
        Styles::PLAIN
    }
}

pub(crate) fn label_style(has_cursor: bool) -> &'static str {
    if has_cursor {
        Styles::BOLD
    } else {
        Styles::PLAIN
    }
}
