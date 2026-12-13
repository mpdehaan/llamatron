// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides which keys a settings page has, and what they do.

use std::rc::Rc;

use llamatron_session::drawing::geometry::Size;

use super::form::{FieldPageContent, FormKeyPress};
use super::visible_fields::{ButtonArrangement, FieldPlace, VisibleFields};
use super::{toggle_section, Cursor, FieldKeyPress, FieldPage, FIRST_FIELD};
use crate::dialogs::DialogAnswer;
use crate::fields::field::{Edit, Field, KeyContext};
use crate::fields::question::KeyOutcome;
use crate::fields::tab_box::BoxCursor;
use crate::keybindings::{Binding, FieldPage as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place, StepWay};
use crate::page_core::page::{body_room, legend_lines, Keyed, LegendCount};
use crate::prelude::*;

impl<F: FieldPageContent> FieldPage<F> {
    pub(super) fn press_on_field(
        &mut self,
        app: &mut App,
        visible: &VisibleFields,
        press: FieldKeyPress<'_>,
    ) {
        let FieldKeyPress { field, item, key } = press;
        let at = self.cursor(visible);
        let held_edit = if app.is_key_held { field.held_edit(item) } else { None };
        match field.key_outcome(item, self.form.slot_keys()) {
            Some(KeyOutcome::Rename) => self.rename_from_field(app, Some(at)),
            Some(KeyOutcome::Section) => toggle_section(app, &field.label),
            Some(KeyOutcome::Across) => self.move_into_next_column(app, visible),
            Some(KeyOutcome::Edit(edit)) => {
                self.apply_edit(app, at, held_edit.unwrap_or(edit));
            }
            Some(KeyOutcome::OpenDialog(question)) => self.ask(app, at, question),
            None => self.press_page_key(app, self.own_key(visible, item, key)),
        }
    }

    pub(super) fn press_page_key(&mut self, app: &mut App, press: FormKeyPress<'_>) {
        let entries = self.form.key_entries();
        let entry = entries.iter().find(|entry| press.item.is(entry.binding));
        if let Some(entry) = entry.filter(|entry| (entry.when)(&self.form, app, press.row)) {
            (entry.action)(&mut self.form, app, &press);
        }
        if let Some(step) = self.form.take_cursor_step() {
            let visible = self.visible();
            let next = visible.step(self.state.cursor, step, ButtonArrangement::Stacked);
            self.state.put_cursor(next);
        }
    }

    pub(super) fn own_key<'a>(
        &self,
        visible: &'a VisibleFields,
        item: &'a KeyItem,
        key: &'a str,
    ) -> FormKeyPress<'a> {
        let row = visible.field(self.cursor_place(visible));
        FormKeyPress { item, key, row }
    }

    /// The most lines the legend takes with the cursor at any stop of any tab, the cursor and tab left as they were.
    fn longest_legend(&mut self, app: &App, width: usize) -> usize {
        let (cursor, cell, chosen) = (self.state.cursor, self.state.cell, self.visible.chosen);
        let mut most = 0;
        for tab in 0..self.visible.tab_count() {
            self.choose_tab(tab);
            for (place, stop_cell) in self.visible.cursor_stops() {
                (self.state.cursor, self.state.cell) = (place, stop_cell);
                most = most.max(legend_lines(&*self, app, width));
            }
        }
        self.choose_tab(chosen);
        (self.state.cursor, self.state.cell) = (cursor, cell);
        most
    }

    /// Opens a tab of the box in the fields the keys read; the page has just built them, so it alone holds them.
    fn choose_tab(&mut self, tab: usize) {
        if let Some(visible) = Rc::get_mut(&mut self.visible) {
            visible.choose_tab(tab);
        }
    }

    pub(super) fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.form.class(), binding)
    }

    pub(super) fn own_keys(&self, app: &App, row: Option<&Field>) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for entry in self.form.key_entries() {
            if (entry.when)(&self.form, app, row) {
                keys.push(self.bind(entry.binding));
            }
        }
        keys
    }

    pub(super) fn box_keys(
        &self,
        app: &App,
        visible: &VisibleFields,
        row: Option<&Field>,
    ) -> Vec<KeyItem> {
        let has_other_tabs = visible.tab_box().is_some_and(|tab_box| tab_box.tabs.len() > 1);
        let other_tabs = has_other_tabs.then(|| self.bind(&Keys::TAB_PAGES));
        let (here, first) = match self.cursor_place(visible).box_cursor() {
            None => return vec![self.bind(&Keys::TO_TABS)],
            // If the tab has no fields, the cursor stays on the row of tabs, and PgUp and PgDn
            // still change tabs.
            Some(BoxCursor::Tabs) => (None, self.bind(&Keys::INTO_TAB)),
            Some(BoxCursor::Field(here)) => (Some(here), self.bind(&Keys::TO_TABS)),
        };
        let mut keys = vec![first];
        keys.extend(other_tabs);
        let Some(here) = here else {
            return keys;
        };
        let beside = self.box_layout(app, visible).has_columns_beside(here);
        if !row.is_some_and(Field::is_cells) && beside {
            keys.push(self.bind(&Keys::ACROSS));
        }
        keys
    }

    /// What ESC does where the cursor is: on a page that leaves one layer at a time, a panel's field goes to its tree
    /// and a tree's node or a tab's field to the row of tabs; elsewhere ESC leaves.
    fn escape_binding(&self, visible: &VisibleFields) -> &'static Binding {
        let FieldPlace::InTab(_) = self.cursor_place(visible) else {
            return &Keys::BACK;
        };
        if !self.form.escapes_by_layer() {
            return &Keys::BACK;
        }
        let in_panel = visible.in_tab.iter().any(Field::is_tree_node)
            && self.field_under_cursor(visible).is_some_and(|field| !field.is_tree_node());
        if in_panel {
            &Keys::ESCAPE_TO_LIST
        } else {
            &Keys::ESCAPE_TO_TABS
        }
    }

    /// The tree's node whose panel shows, or its first node.
    fn chosen_node(visible: &VisibleFields) -> Option<FieldPlace> {
        let chosen = visible.in_tab.iter().position(Field::is_chosen_node);
        let first = visible.in_tab.iter().position(Field::is_tree_node);
        chosen.or(first).map(FieldPlace::InTab)
    }

    fn is_on_sides(&self, visible: &VisibleFields) -> bool {
        self.cursor_place(visible) == FieldPlace::Sides
    }

    /// Goes up to the row of sides, if the page has one, and then off the page.
    fn leave(&mut self, app: &mut App, visible: &VisibleFields) {
        if visible.sides.is_some() && !self.is_on_sides(visible) {
            self.state.put_cursor(FieldPlace::Sides);
        } else {
            app.go_back();
        }
    }

    fn step_side(&self, app: &mut App, visible: &VisibleFields, step: StepWay) {
        let Some(sides) = visible.sides else { return };
        if stepped_place(sides.open, sides.names.len(), step) != sides.open {
            self.form.open_other_side(app);
        }
    }

    pub(super) fn rename_from_field(&mut self, app: &mut App, name_cursor: Option<Cursor>) {
        if self.form.rename(app).is_some() {
            return;
        }
        if let Some(at) = name_cursor {
            self.apply_edit(app, at, Edit::Enter);
        }
    }
}

impl<F: FieldPageContent> Keyed for FieldPage<F> {
    fn lay_out(&mut self, app: &App, screen: Size) {
        self.rebuild(app);
        let count = LegendCount {
            width: screen.width,
            revision: app.session.document.revision(),
            places: self.visible.places().len(),
        };
        if self.state.legend_counted != Some(count) {
            self.state.legend_lines = self.longest_legend(app, screen.width);
            self.state.legend_counted = Some(count);
        }
        let room = body_room(&*self, app, screen.width, screen.height);
        self.sync_after_layout(app, screen.width, room);
    }

    fn returned_to(&mut self, app: &mut App) {
        self.form.returned_to(app);
    }

    fn answered(&mut self, app: &mut App, answer: DialogAnswer) {
        let Some((at, pending)) = self.pending_question.take() else {
            return;
        };
        let Some(edit) = pending.edit_from_answer(answer) else {
            return;
        };
        // An answer can lead to another question, such as a choice that asks for a number.
        self.apply_edit(app, at, edit);
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let visible = self.visible();
        let place = self.cursor_place(&visible);
        let row = visible.field(place);
        if self.form.is_carrying() {
            return self.own_keys(app, row);
        }
        let mut result = vec![self.bind(&Keys::SELECT)];
        let field = self.field_under_cursor(&visible);
        let at = KeyContext {
            class: self.form.class(),
            cell: self.state.cell,
            slot_keys: self.form.slot_keys(),
            open: field.is_some_and(|field| Self::is_open(app, field)),
        };
        if let Some(row) = row {
            result.extend(row.row_keys(&at));
        }
        if let Some(field) = field {
            result.extend(field.value_keys(&at));
        }
        if !visible.places_where(Field::is_name).is_empty() {
            result.push(self.bind(&Keys::RENAME));
        }
        if place.is_button() && self.state.buttons == ButtonArrangement::Row {
            result.push(self.bind(&Keys::ALONG_BUTTONS));
        }
        if visible.tab_box().is_some() {
            result.extend(self.box_keys(app, &visible, row));
        }
        if visible.every_field().any(Field::is_heading) && place.box_cursor().is_none() {
            result.push(self.bind(&Keys::SECTION));
        }
        result.extend(self.own_keys(app, row));
        let mut keys = vec![self.bind(self.escape_binding(&visible))];
        keys.extend(result);
        keys
    }

    /// A field is told the cursor came to it when the cursor moves, and when another tab opens under it.
    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let before = self.state.cursor;
        let tab_before = self.open_tab(app);
        self.press_key(app, item, key);
        let tab_changed = self.open_tab(app) != tab_before;
        if tab_changed {
            self.rebuild(app);
        }
        if self.state.cursor != before || tab_changed {
            self.focus_field(app);
        }
    }
}

impl<F: FieldPageContent> FieldPage<F> {
    /// The label of the tab the page has open, where a tab was chosen.
    fn open_tab(&self, app: &App) -> Option<String> {
        app.view.chosen_tabs.get(self.form.name()).cloned()
    }

    /// Tell the field that the cursor came to.
    fn focus_field(&self, app: &mut App) {
        let visible = self.visible();
        if let Some(field) = self.field_under_cursor(&visible) {
            field.focus(app);
        }
    }

    fn press_key(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let visible = self.visible();
        let step = item.step_of(key);
        if self.form.is_carrying() {
            self.press_page_key(app, self.own_key(&visible, item, key));
        } else if item.is(&Keys::BACK) {
            self.leave(app, &visible);
        } else if item.is(&Keys::ESCAPE_TO_TABS) {
            self.state.put_cursor(FieldPlace::Tabs);
        } else if item.is(&Keys::ESCAPE_TO_LIST) {
            if let Some(node) = Self::chosen_node(&visible) {
                self.state.put_cursor(node);
            }
        } else if item.is(&Keys::SELECT) {
            self.move_cursor(app, &visible, arrow_step(key));
        } else if item.is(&Keys::ALONG_BUTTONS) && self.cursor_place(&visible).is_button() {
            // Left and Right are used both for buttons and for cells.
            self.move_along_buttons(&visible, arrow_step(key));
        } else if item.is(&Keys::ALONG_CELLS) {
            self.move_along_cells(&visible, arrow_step(key));
        } else if item.is(&Keys::ALONG_TABS) && self.is_on_sides(&visible) {
            self.step_side(app, &visible, step);
        } else if item.is(&Keys::ALONG_TABS) {
            self.step_tab(app, &visible, step);
        } else if item.is(&Keys::TO_TABS) {
            self.state.put_cursor(FieldPlace::Tabs);
        } else if item.is(&Keys::INTO_TAB) {
            if !visible.in_tab.is_empty() {
                self.state.put_cursor(FieldPlace::InTab(FIRST_FIELD));
            }
        } else if item.is(&Keys::TAB_PAGES) {
            self.page_through_tabs(app, &visible, step);
        } else if item.is(&Keys::ACROSS) {
            self.move_across(app, &visible, step);
        } else if item.is(&Keys::SECTION) {
            self.jump_section(&visible, step);
        } else if item.is(&Keys::RENAME) {
            let names = visible.places_where(Field::is_name);
            if let Some(place) = names.first().copied() {
                self.rename_from_field(app, Some(Cursor { place, cell: None }));
            }
        } else if let Some(field) = self.field_under_cursor(&visible).cloned() {
            let press = FieldKeyPress { field: &field, item, key };
            self.press_on_field(app, &visible, press);
        } else {
            self.press_page_key(app, self.own_key(&visible, item, key));
        }
    }
}
