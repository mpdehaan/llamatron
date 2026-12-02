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
mod shown;

use std::rc::Rc;

use llamatron_names::{fill, name_templates};
use llamatron_strings::named;

pub use self::form::{on_any_row, Form, OwnKey, OwnOffer};
pub(crate) use self::nodes::map_fields;
pub use self::nodes::Node;
use self::shown::Shown;
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::Handled;
use crate::fields::question::{Awaited, Question};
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

/// What a settings page keeps of its cursor and of how it was last drawn.
#[derive(Default)]
pub struct FormState {
    cursor: usize,
    /// The label of the field the cursor stood on when the page was last laid out, which the next layout finds it
    /// by; none once a key has moved the cursor, or where the cursor is on a row of a list, whose place is its number.
    cursor_label: Option<String>,
    cell: usize,
    box_width: usize,
    stacked_buttons: bool,
    first_line: usize,
    /// The first of the tab box's rows shown, where the box is cut to fit the page.
    first_box_row: usize,
}

impl FormState {
    /// Put the cursor on a row, as a key that moves it does.
    fn put_cursor(&mut self, row: usize) {
        self.cursor = row;
        self.cursor_label = None;
    }
}

/// What drawing the page settles, which the layout step keeps for its keys and its next drawing: the tab box's width
/// and first row shown where it has one, whether its buttons stack, and its first line shown.
#[derive(Clone, Copy, Default)]
struct Settled {
    box_width: Option<usize>,
    first_box_row: Option<usize>,
    stacked_buttons: bool,
    first_line: usize,
}

pub struct FieldPage<F: Form> {
    pub form: F,
    state: FormState,
    /// What the page shows, built from its form when the page is laid out, which the tracker does before each key
    /// and after it, and only read between, by drawing, by a key and by a dialog's answer: shared, so that a row of it
    /// can be handed to what changes the page.
    held: Rc<Shown>,
    /// Where the cursor was when the page opened a dialog, which is the field the dialog asks for, and what its
    /// answer means.
    asking: Option<(Cursor, Awaited)>,
}

/// Where the cursor is: the row, and the cell along it where the row is a row of cells.
#[derive(Clone, Copy)]
struct Cursor {
    row: usize,
    cell: Option<usize>,
}

/// A key as pressed on a field: the field, the key's binding and the key's own name.
#[derive(Clone, Copy)]
struct PressedKey<'a> {
    field: &'a Field,
    item: &'a KeyItem,
    key: &'a str,
}

/// A section heading opened where closed and closed where open, remembered by its label for the session.
fn toggle_section(app: &mut App, label: &str) {
    app.session.open_field_sections.toggle(label);
}

impl<F: Form> FieldPage<F> {
    /// The field or button the cursor is on, by its label, so that every field's keys are tried.
    fn cursor_place(&self) -> String {
        let shown = self.shown();
        let field = shown
            .fields
            .get(self.place(&shown))
            .map(|field| field.label.trim().to_string())
            .unwrap_or_default();
        let kind = self.form.edited_kind();
        // A field in a tab box is told apart by its tab, since two tabs may hold fields of one name.
        let tab = shown.tab_box().filter(|_| self.in_box(&shown));
        let Some(tab) = tab.and_then(|tab_box| tab_box.tabs.get(shown.chosen)) else {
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
            held: Rc::default(),
            asking: None,
        }
    }

    /// Where the cursor is among the fields shown.
    fn cursor(&self, shown: &Shown) -> Cursor {
        let row = self.place(shown);
        let cells = shown.fields.get(row).filter(|field| field.is_cells());
        let cell = cells
            .filter(|field| !field.cells.is_empty())
            .map(|field| self.cell_place(field));
        Cursor { row, cell }
    }

    /// The field at a place the cursor was: the row, or the cell of it.
    fn field_at(shown: &Shown, at: Cursor) -> Option<&Field> {
        let row = shown.fields.get(at.row)?;
        match at.cell {
            Some(cell) => row.cells.get(cell),
            None => Some(row),
        }
    }

    /// Ask a control's question in its dialog, remembering which field asked and what the answer will mean.
    fn ask(&mut self, app: &mut App, at: Cursor, question: Question) {
        self.asking = Some((at, question.ask(app)));
    }

    /// Hand an edit to its control's handler, then ask what the handler asks for, or refuse as it refuses; an edit
    /// the control has no handler for does nothing.
    fn apply_edit(&mut self, app: &mut App, at: Cursor, edit: Edit) {
        let shown = self.shown();
        let Some(field) = Self::field_at(&shown, at) else {
            return;
        };
        match field.handle(app, edit) {
            Some(Handled::Asks(question)) => self.ask(app, at, question),
            Some(Handled::Refused(refusal)) => app.refuse(refusal),
            Some(Handled::Done) | None => {}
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

    /// What the page shows, as last built.
    fn shown(&self) -> Rc<Shown> {
        Rc::clone(&self.held)
    }

    /// Build what the page shows from its form as the set stands now, and keep it.
    fn build(&mut self, app: &App) {
        self.held = Rc::new(self.built(app));
    }

    fn built(&self, app: &App) -> Shown {
        let nodes = self.form.form(app);
        let mut fields = Vec::new();
        let mut chosen = 0;
        let mut open_now = true;
        for node in &nodes {
            match node {
                Node::TabBox(tab_box) => {
                    chosen = self.chosen_tab(app, tab_box);
                    fields.push(Field::tab_row(&tab_box.label));
                    fields.extend(tab_box.tabs[chosen].every_field().into_iter().cloned());
                }
                Node::Field(field) if field.is_heading() => {
                    fields.push(field.as_ref().clone());
                    open_now = Self::is_open(app, field);
                }
                Node::Field(field) => {
                    if open_now || field.is_button() {
                        fields.push(field.as_ref().clone());
                    }
                }
            }
        }
        Shown {
            nodes,
            fields,
            chosen,
        }
    }

    /// The cursor's place, within the fields shown.
    fn place(&self, shown: &Shown) -> usize {
        self.state.cursor.min(shown.fields.len().saturating_sub(1))
    }

    /// The cell the cursor is on in a row of cells, within the row's cells.
    fn cell_place(&self, field: &Field) -> usize {
        self.state.cell.min(field.cells.len().saturating_sub(1))
    }

    fn cell_field<'a>(&self, shown: &'a Shown) -> Option<&'a Field> {
        let field = shown.fields.get(self.place(shown))?;
        if !field.is_cells() || field.cells.is_empty() {
            return Some(field);
        }
        Some(&field.cells[self.cell_place(field)])
    }

    /// The label a field is found by at the next layout: its own, where it has one and is no row of a list, since a
    /// list's rows may share a name and are known by their number.
    fn label_to_find(field: &Field) -> Option<String> {
        let listed = field.list_index().is_some() || field.is_last_in_list();
        let label = field.label.trim();
        (!listed && !label.is_empty()).then(|| label.to_string())
    }

    /// Put the cursor back on the field it stood on at the last layout, where rows have come or gone above it since,
    /// as an Undo takes a row out of a list: the nearest field with its label, or where it is, should none have it.
    fn find_cursor_row(&mut self, shown: &Shown) {
        let Some(label) = self.state.cursor_label.take() else {
            return;
        };
        let place = self.place(shown);
        let rows = 0..shown.fields.len();
        let labeled =
            rows.filter(|row| Self::label_to_find(&shown.fields[*row]).as_ref() == Some(&label));
        if let Some(found) = labeled.min_by_key(|row| row.abs_diff(place)) {
            self.state.cursor = found;
        }
    }

    /// The cursor kept on its field and within the fields shown and its row's cells, and what drawing the page settles kept for its keys
    /// and its next drawing.
    fn settle(&mut self, app: &App, width: usize, room: usize) {
        let shown = self.shown();
        self.find_cursor_row(&shown);
        let place = self.place(&shown);
        self.state.cursor = place;
        if let Some(field) = shown.fields.get(place) {
            self.state.cell = self.cell_place(field);
            self.state.cursor_label = Self::label_to_find(field);
        }
        let settled = self.draw(app, width, room).settled;
        if let Some(box_width) = settled.box_width {
            self.state.box_width = box_width;
        }
        if let Some(first_box_row) = settled.first_box_row {
            self.state.first_box_row = first_box_row;
        }
        self.state.stacked_buttons = settled.stacked_buttons;
        self.state.first_line = settled.first_line;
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
        map.mark_place(&self.cursor_place());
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
