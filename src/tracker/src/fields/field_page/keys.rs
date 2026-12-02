// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings page under the keys: the keys it offers where the cursor is, and what pressing each does.

use super::form::{Form, FormKeyPress};
use super::visible_fields::VisibleFields;
use super::{toggle_section, Cursor, FieldKeyPress, FieldPage, FIRST_SPOT};
use crate::dialogs::Answer;
use crate::fields::field::{Edit, Field, KeysAt};
use crate::fields::question::KeyOutcome;
use crate::fields::tab_box::BoxCursor;
use crate::keybindings::{Binding, FieldPage as Keys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::arrow_step;
use crate::page_core::app::App;
use crate::page_core::page::{body_room, Keyed};
use crate::widgets::geometry::Size;

impl<F: Form> FieldPage<F> {
    /// A key on a field: ENTER on a Name renames, a heading's key opens or closes its section, a field's own edit is asked
    /// or applied, and any other key is the page's.
    pub(super) fn press_on_field(
        &mut self,
        app: &mut App,
        visible: &VisibleFields,
        pressed: FieldKeyPress<'_>,
    ) {
        let FieldKeyPress { field, item, key } = pressed;
        let at = self.cursor(visible);
        match field.key_outcome(item, self.form.slot_keys()) {
            Some(KeyOutcome::Rename) => self.rename_from_field(app, Some(at)),
            Some(KeyOutcome::Section) => toggle_section(app, &field.label),
            Some(KeyOutcome::Edit(edit)) => self.apply_edit(app, at, edit),
            Some(KeyOutcome::OpenDialog(question)) => self.ask(app, at, question),
            None => self.press_page_key(app, self.own_key(visible, item, key)),
        }
    }

    /// Press one of the page's own keys on the row under the cursor, ask what the key asks, and put the cursor where the
    /// page wants it.
    pub(super) fn press_page_key(&mut self, app: &mut App, pressed: FormKeyPress<'_>) {
        let entries = self.form.key_entries();
        let entry = entries.iter().find(|entry| pressed.item.is(entry.binding));
        if let Some(entry) = entry.filter(|entry| (entry.when)(&self.form, app, pressed.row)) {
            (entry.action)(&mut self.form, app, &pressed);
        }
        if let Some(step) = self.form.cursor_follows() {
            let place = self.state.cursor;
            let followed = place.checked_add_signed(step.offset() as isize);
            self.state.put_cursor(followed.unwrap_or(place));
        }
    }

    /// One of the page's own keys as pressed, on the row under the cursor.
    pub(super) fn own_key<'a>(
        &self,
        visible: &'a VisibleFields,
        item: &'a KeyItem,
        key: &'a str,
    ) -> FormKeyPress<'a> {
        let place = self.cursor_row(visible);
        FormKeyPress {
            item,
            key,
            row: visible.fields.get(place),
            row_index: place,
        }
    }

    pub(super) fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.form.class(), binding)
    }

    /// The page's own keys offered on the row under the cursor.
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
        if visible.box_place().is_none() {
            return Vec::new();
        }
        let here = match self.box_cursor(visible) {
            // A tab with no field leaves the cursor on the row of tabs, from where the tabs still turn.
            Some(BoxCursor::Tabs) => {
                return vec![self.bind(&Keys::INTO_TAB), self.bind(&Keys::TAB_PAGES)];
            }
            None => return vec![self.bind(&Keys::TO_TABS)],
            Some(BoxCursor::Field(here)) => here,
        };
        let mut keys = vec![self.bind(&Keys::TO_TABS), self.bind(&Keys::TAB_PAGES)];
        let beside = self.box_layout(app, visible).has_columns_beside(here);
        if !row.is_some_and(Field::is_cells) && beside {
            keys.push(self.bind(&Keys::ACROSS));
        }
        keys
    }

    /// Rename what the page shows from its Name field, or hand ENTER to the field's own handlers where the page renames
    /// another way.
    pub(super) fn rename_from_field(&mut self, app: &mut App, name_at: Option<Cursor>) {
        if self.form.rename(app).is_some() {
            return;
        }
        if let Some(at) = name_at {
            self.apply_edit(app, at, Edit::Enter);
        }
    }
}

impl<F: Form> Keyed for FieldPage<F> {
    fn lay_out(&mut self, app: &App, screen: Size) {
        self.rebuild(app);
        let room = body_room(&*self, app, screen.width, screen.height);
        self.sync_after_layout(app, screen.width, room);
    }

    fn answered(&mut self, app: &mut App, answer: Answer) {
        let Some((at, pending)) = self.pending_question.take() else {
            return;
        };
        let Some(edit) = pending.edit_from_answer(app, answer) else {
            return;
        };
        // An answer may ask again, as a picker's choice of a number to type does.
        self.apply_edit(app, at, edit);
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let visible = self.visible();
        let place = self.cursor_row(&visible);
        let row = visible.fields.get(place);
        // In Move mode only the keys that carry and drop the row work.
        if self.form.carrying() {
            return self.own_keys(app, row);
        }
        let mut result = vec![self.bind(&Keys::SELECT)];
        let field = self.field_under_cursor(&visible);
        let at = KeysAt {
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
        if visible.fields.iter().any(Field::is_name) {
            result.push(self.bind(&Keys::RENAME));
        }
        if place >= visible.first_button_place() && field.is_some() && !self.state.stacked_buttons {
            result.push(self.bind(&Keys::ALONG_BUTTONS));
        }
        if visible.tab_box().is_some() {
            result.extend(self.box_keys(app, &visible, row));
        }
        // PgUp and PgDn turn the tabs on the row of tabs, as inside the box.
        let on_tabs = visible.box_place() == Some(self.cursor_row(&visible));
        if visible.every_field().any(Field::is_heading) && !self.in_box(&visible) && !on_tabs {
            result.push(self.bind(&Keys::SECTION));
        }
        result.extend(self.own_keys(app, row));
        let mut keys = vec![self.bind(&Keys::BACK)];
        keys.extend(result);
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let visible = self.visible();
        let step = item.step_of(key);
        if self.form.carrying() {
            self.press_page_key(app, self.own_key(&visible, item, key));
        } else if item.is(&Keys::BACK) {
            app.go_back();
        } else if item.is(&Keys::SELECT) {
            self.move_cursor(app, &visible, arrow_step(key));
        } else if item.is(&Keys::ALONG_BUTTONS)
            && self.cursor_row(&visible) >= visible.first_button_place()
        {
            // Left and Right are the one shared moving pair, along the buttons where the cursor is on them and along a
            // row's cells elsewhere.
            self.move_along_buttons(&visible, arrow_step(key));
        } else if item.is(&Keys::ALONG_CELLS) {
            self.move_along_cells(&visible, arrow_step(key));
        } else if item.is(&Keys::ALONG_TABS) {
            self.step_tab(app, &visible, step);
        } else if item.is(&Keys::TO_TABS) {
            self.put_in_box(&visible, BoxCursor::Tabs);
        } else if item.is(&Keys::INTO_TAB) {
            if visible.box_field_count() > 0 {
                self.put_in_box(&visible, BoxCursor::Field(FIRST_SPOT));
            }
        } else if item.is(&Keys::TAB_PAGES) {
            self.page_through_tabs(app, &visible, step);
        } else if item.is(&Keys::ACROSS) {
            self.move_across(app, &visible, step);
        } else if item.is(&Keys::SECTION) {
            self.jump_section(&visible, step);
        } else if item.is(&Keys::RENAME) {
            // Rename is offered where the Name shows: on a page of tabs, on the tab that holds it.
            let row = visible.fields.iter().position(Field::is_name);
            if let Some(row) = row {
                self.rename_from_field(app, Some(Cursor { row, cell: None }));
            }
        } else if let Some(field) = self.field_under_cursor(&visible).cloned() {
            let pressed = FieldKeyPress {
                field: &field,
                item,
                key,
            };
            self.press_on_field(app, &visible, pressed);
        } else {
            self.press_page_key(app, self.own_key(&visible, item, key));
        }
    }
}
