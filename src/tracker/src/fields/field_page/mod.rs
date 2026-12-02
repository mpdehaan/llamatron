// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings page: settings
//! in a column, a tab box among them, and buttons under them, where the keys depend on the setting under the cursor. A page
//! of settings says only its form and what its edits store; this draws it and moves its cursor.

mod cursor;
mod drawing;
mod form;
mod keys;
mod nodes;
mod visible_fields;

use std::rc::Rc;

use llamatron_names::{fill, name_templates};
use llamatron_strings::named;

pub use self::form::{on_any_row, Form, FormKeyEntry, FormKeyPress};
pub use self::nodes::Node;
use self::visible_fields::{ButtonArrangement, FieldPlace, VisibleFields};
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::EditOutcome;
use crate::fields::question::{PendingAnswer, Question};
use crate::fields::tab_box::TabBox;
use crate::keybindings::KeyClass;
use crate::keys::shown::KeyItem;
use crate::page_core::app::App;
use crate::page_core::page::{Drawn, Identity, Named, Page};
use crate::widgets::map::Map;

/// How wide a tab box is drawn before the page has been drawn at a width.
const BOX_WIDTH: usize = 80;

/// The fewest rows a tab box cut to fit its page still shows.
const FEWEST_BOX_ROWS: usize = 3;

/// The place of a tab's first field among its spots.
const FIRST_SPOT: usize = 0;

/// A settings page's cursor and the measurements of its last layout.
#[derive(Default)]
pub struct FormState {
    cursor: FieldPlace,
    /// The label of the cursor's field at the last layout, which the next layout finds the field by. It is None once a
    /// key has moved the cursor. A list's row has none, because its index identifies it.
    cursor_label: Option<String>,
    cell: usize,
    box_width: usize,
    buttons: ButtonArrangement,
    first_line: usize,
    /// The first of the tab box's rows shown, where the box is cut to fit the page.
    first_box_row: usize,
}

impl FormState {
    /// Move the cursor to a place.
    fn put_cursor(&mut self, place: FieldPlace) {
        self.cursor = place;
        self.cursor_label = None;
    }
}

/// The measurements one drawing of the page produces. The layout step saves them in `FormState` for the keys and the
/// next drawing. The box's are None if the page has no tab box.
#[derive(Clone, Copy, Default)]
struct LayoutMetrics {
    box_width: Option<usize>,
    first_box_row: Option<usize>,
    buttons: ButtonArrangement,
    first_line: usize,
}

pub struct FieldPage<F: Form> {
    pub form: F,
    state: FormState,
    /// The fields now visible, built from the page's form when the page is laid out, which the tracker does before each key
    /// and after it, and only read between, by drawing, by a key and by a dialog's answer: shared, so that a row of it
    /// can be handed to what changes the page.
    visible: Rc<VisibleFields>,
    /// Where the cursor was when the page opened a dialog, which is the field the dialog asks for, and what its
    /// answer means.
    pending_question: Option<(Cursor, PendingAnswer)>,
}

/// The cursor's place, and its cell if the field there is a row of cells.
#[derive(Clone, Copy)]
struct Cursor {
    place: FieldPlace,
    cell: Option<usize>,
}

/// A key as pressed on a field: the field, the key's binding and the key's own name.
#[derive(Clone, Copy)]
struct FieldKeyPress<'a> {
    field: &'a Field,
    item: &'a KeyItem,
    key: &'a str,
}

/// A section heading opened where closed and closed where open, remembered by its label for the session.
fn toggle_section(app: &mut App, label: &str) {
    app.session.open_field_sections.toggle(label);
}

impl<F: Form> FieldPage<F> {
    /// A name for the cursor's field, which the key tour uses to try every field's keys.
    fn cursor_field_name(&self) -> String {
        let visible = self.visible();
        let place = self.cursor_place(&visible);
        let field = visible
            .field(place)
            .map(|field| field.label.trim().to_string())
            .unwrap_or_default();
        let kind = self.form.edited_kind();
        // The name includes the tab, because two tabs may have fields with the same label.
        let tab = visible.tab_box().filter(|_| place.is_in_tab());
        let Some(tab) = tab.and_then(|tab_box| tab_box.tabs.get(visible.chosen)) else {
            return named(
                name_templates::PLACE_KIND,
                &[
                    (fill::KIND, kind.into()),
                    (fill::NAME, field.as_str().into()),
                ],
            );
        };
        named(
            name_templates::PLACE_IN_TAB,
            &[
                (fill::KIND, kind.into()),
                (fill::TAB, tab.label.as_str().into()),
                (fill::NAME, field.as_str().into()),
            ],
        )
    }

    pub fn new(form: F) -> FieldPage<F> {
        let state = FormState {
            box_width: BOX_WIDTH,
            ..FormState::default()
        };
        FieldPage {
            form,
            state,
            visible: Rc::default(),
            pending_question: None,
        }
    }

    /// The cursor's place and cell now.
    fn cursor(&self, visible: &VisibleFields) -> Cursor {
        let place = self.cursor_place(visible);
        let cells = visible
            .field(place)
            .filter(|field| !field.cells().is_empty());
        let cell = cells.map(|field| self.cursor_cell(field));
        Cursor { place, cell }
    }

    /// The field or cell that a cursor is on.
    fn field_at(visible: &VisibleFields, at: Cursor) -> Option<&Field> {
        let row = visible.field(at.place)?;
        match at.cell {
            Some(cell) => row.cells().get(cell),
            None => Some(row),
        }
    }

    /// Ask a control's question in its dialog, remembering which field asked and what the answer will mean.
    fn ask(&mut self, app: &mut App, at: Cursor, question: Question) {
        self.pending_question = Some((at, question.ask(app)));
    }

    /// Hand an edit to its control's handler, then ask what the handler asks for, or refuse as it refuses; an edit
    /// the control has no handler for does nothing.
    fn apply_edit(&mut self, app: &mut App, at: Cursor, edit: Edit) {
        let visible = self.visible();
        let Some(field) = Self::field_at(&visible, at) else {
            return;
        };
        match field.handle(app, edit) {
            Some(EditOutcome::OpenDialog(question)) => self.ask(app, at, question),
            Some(EditOutcome::Refused(refusal)) => app.refuse(refusal),
            Some(EditOutcome::Done) | None => {}
        }
    }

    fn is_open(app: &App, field: &Field) -> bool {
        app.session.open_field_sections.is_open(&field.label) != field.is_open_by_default()
    }

    fn chosen_tab(&self, app: &App, tab_box: &TabBox) -> usize {
        tab_box.tab_named(
            app.session
                .chosen_tabs
                .get(self.form.name())
                .map(String::as_str),
        )
    }

    /// The visible fields, as last built.
    fn visible(&self) -> Rc<VisibleFields> {
        Rc::clone(&self.visible)
    }

    /// Build the visible fields from the page's form as the set stands now, and cache them until the next layout.
    fn rebuild(&mut self, app: &App) {
        self.visible = Rc::new(self.build_visible(app));
    }

    fn build_visible(&self, app: &App) -> VisibleFields {
        let nodes = self.form.form(app);
        let chosen = nodes.iter().find_map(|node| match node {
            Node::TabBox(tab_box) => Some(self.chosen_tab(app, tab_box)),
            Node::Field(_) => None,
        });
        let is_open = |field: &Field| Self::is_open(app, field);
        VisibleFields::of(nodes, chosen.unwrap_or_default(), &is_open)
    }

    /// The cursor's place, clamped to the visible fields.
    fn cursor_place(&self, visible: &VisibleFields) -> FieldPlace {
        visible.clamped(self.state.cursor)
    }

    /// The cursor's cell in a row of cells, clamped to the row.
    fn cursor_cell(&self, field: &Field) -> usize {
        self.state.cell.min(field.cells().len().saturating_sub(1))
    }

    fn field_under_cursor<'a>(&self, visible: &'a VisibleFields) -> Option<&'a Field> {
        let field = visible.field(self.cursor_place(visible))?;
        let cell = field.cells().get(self.cursor_cell(field));
        Some(cell.unwrap_or(field))
    }

    /// The label a field is found by at the next layout: its own, where it has one and is no row of a list, since a
    /// list's rows may share a name and are known by their number.
    fn cursor_label_of(field: &Field) -> Option<String> {
        let listed = field.list_index().is_some() || field.is_last_in_list();
        let label = field.label.trim();
        (!listed && !label.is_empty()).then(|| label.to_string())
    }

    /// Put the cursor back on its field if rows were added or removed above it, as when an undo removes a list's row.
    /// The field is the nearest with the same label in the cursor's part of the page.
    fn restore_cursor_by_label(&mut self, visible: &VisibleFields) {
        let Some(label) = self.state.cursor_label.take() else {
            return;
        };
        let has_label = |field: &Field| Self::cursor_label_of(field).as_ref() == Some(&label);
        if let Some(found) = visible.nearest_in_part(self.state.cursor, has_label) {
            self.state.cursor = found;
        }
    }

    /// Put the cursor back on its field, clamp it to the visible fields and its row's cells, and save the layout's
    /// measurements.
    fn sync_after_layout(&mut self, app: &App, width: usize, height: usize) {
        let visible = self.visible();
        self.restore_cursor_by_label(&visible);
        let place = self.cursor_place(&visible);
        self.state.cursor = place;
        if let Some(field) = visible.field(place) {
            self.state.cell = self.cursor_cell(field);
            self.state.cursor_label = Self::cursor_label_of(field);
        }
        let metrics = self.draw(app, width, height).metrics;
        if let Some(box_width) = metrics.box_width {
            self.state.box_width = box_width;
        }
        if let Some(first_box_row) = metrics.first_box_row {
            self.state.first_box_row = first_box_row;
        }
        self.state.buttons = metrics.buttons;
        self.state.first_line = metrics.first_line;
    }
}

impl<F: Form> Named for FieldPage<F> {
    fn name(&self) -> &'static str {
        self.form.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.form.class()
    }
}

impl<F: Form> Page for FieldPage<F> {
    /// The settings, the buttons and the remarks; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let mut map = Map::default();
        map.mark_place(&self.cursor_field_name());
        Drawn {
            lines: self.draw(app, width, height).lines,
            map,
        }
    }

    fn identity(&self) -> &dyn Identity {
        &self.form
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        &mut self.form
    }
}
