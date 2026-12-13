// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of settings, with an optional tab box and buttons.

mod cursor;
mod drawing;
mod form;
mod keys;
mod nodes;
mod visible_fields;

use std::rc::Rc;

use llamatron_session::drawing::map::{Map, PageImage};

pub(crate) use self::form::{FieldPageContent, FormKeyEntry, FormKeyPress, PageSides};
pub(crate) use self::nodes::Node;
use self::visible_fields::{ButtonArrangement, FieldPlace, VisibleFields};
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::EditOutcome;
use crate::fields::question::{PendingAnswer, Question};
use crate::fields::tab_box::TabBox;
use crate::keybindings::KeyClass;
use crate::keys::shown::KeyItem;
use crate::page_core::page::{HasKeyClass, Identity, LegendCount, Page};
use crate::prelude::*;

const BOX_WIDTH: usize = 80;

const MIN_BOX_ROWS: usize = 3;

const FIRST_FIELD: usize = 0;

#[derive(Default)]
pub(crate) struct FieldPageState {
    cursor: FieldPlace,
    /// The next layout uses this label to find the cursor's field again. It is None after a key
    /// moves the cursor, and for rows of a list.
    cursor_label: Option<String>,
    cell: usize,
    box_width: usize,
    buttons: ButtonArrangement,
    first_line: usize,
    first_box_row: usize,
    /// The most lines the legend takes wherever the cursor stands, on any tab, kept for it.
    legend_lines: usize,
    /// What the legend's lines were counted for, so that they are counted again only when it changes.
    legend_counted: Option<LegendCount>,
}

impl FieldPageState {
    fn put_cursor(&mut self, place: FieldPlace) {
        self.cursor = place;
        self.cursor_label = None;
    }
}

#[derive(Clone, Copy, Default)]
struct LayoutMetrics {
    box_width: Option<usize>,
    first_box_row: Option<usize>,
    buttons: ButtonArrangement,
    first_line: usize,
}

pub(crate) struct FieldPage<F: FieldPageContent> {
    pub(crate) form: F,
    state: FieldPageState,
    /// Built when the page is laid out, before and after every key. It is shared so that a field
    /// can be read while the page changes.
    visible: Rc<VisibleFields>,
    pending_question: Option<(Cursor, PendingAnswer)>,
}

#[derive(Clone, Copy)]
struct Cursor {
    place: FieldPlace,
    cell: Option<usize>,
}

#[derive(Clone, Copy)]
struct FieldKeyPress<'a> {
    field: &'a Field,
    item: &'a KeyItem,
    key: &'a str,
}

fn toggle_section(app: &mut App, label: &str) {
    app.view.open_field_sections.toggle(label);
}

impl<F: FieldPageContent> FieldPage<F> {
    fn cursor_field_name(&self) -> String {
        let visible = self.visible();
        let place = self.cursor_place(&visible);
        let field =
            visible.field(place).map(|field| field.label.trim().to_string()).unwrap_or_default();
        let kind = self.form.edited_kind();
        // Includes the tab, because fields on different tabs can have the same label.
        let tab = visible.tab_box().filter(|_| place.is_in_tab());
        let Some(tab) = tab.and_then(|tab_box| tab_box.tabs.get(visible.chosen)) else {
            return named(
                crate::constants::name_templates::PLACE_KIND,
                &[(fill::KIND, kind.into()), (fill::NAME, field.as_str().into())],
            );
        };
        named(
            crate::constants::name_templates::PLACE_IN_TAB,
            &[
                (fill::KIND, kind.into()),
                (fill::TAB, tab.label.as_str().into()),
                (fill::NAME, field.as_str().into()),
            ],
        )
    }

    pub(crate) fn new(form: F) -> FieldPage<F> {
        let state = FieldPageState { box_width: BOX_WIDTH, ..FieldPageState::default() };
        FieldPage { form, state, visible: Rc::default(), pending_question: None }
    }

    fn cursor(&self, visible: &VisibleFields) -> Cursor {
        let place = self.cursor_place(visible);
        let cells = visible.field(place).filter(|field| !field.cells().is_empty());
        let cell = cells.map(|field| self.cursor_cell(field));
        Cursor { place, cell }
    }

    fn field_at(visible: &VisibleFields, at: Cursor) -> Option<&Field> {
        let row = visible.field(at.place)?;
        match at.cell {
            Some(cell) => row.cells().get(cell),
            None => Some(row),
        }
    }

    fn ask(&mut self, app: &mut App, at: Cursor, question: Question) {
        self.pending_question = Some((at, question.ask(app)));
    }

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
        app.view.open_field_sections.is_open(&field.label) != field.is_open_by_default()
    }

    fn chosen_tab(&self, app: &App, tab_box: &TabBox) -> usize {
        tab_box.tab_named(app.view.chosen_tabs.get(self.form.name()).map(String::as_str))
    }

    fn visible(&self) -> Rc<VisibleFields> {
        Rc::clone(&self.visible)
    }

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
            .with_sides(self.form.sides(app))
    }

    /// The page with the cursor on its row of sides, as moving along that row opens the other.
    pub(crate) fn on_its_sides(form: F) -> FieldPage<F> {
        let mut page = FieldPage::new(form);
        page.state.put_cursor(FieldPlace::Sides);
        page
    }

    fn cursor_place(&self, visible: &VisibleFields) -> FieldPlace {
        visible.clamped(self.state.cursor)
    }

    fn cursor_cell(&self, field: &Field) -> usize {
        self.state.cell.min(field.cells().len().saturating_sub(1))
    }

    fn field_under_cursor<'a>(&self, visible: &'a VisibleFields) -> Option<&'a Field> {
        let field = visible.field(self.cursor_place(visible))?;
        let cell = field.cells().get(self.cursor_cell(field));
        Some(cell.unwrap_or(field))
    }

    /// None for a row of a list, because rows can have the same name.
    fn label_for_cursor(field: &Field) -> Option<String> {
        let listed = field.list_index().is_some() || field.is_last_in_list();
        let label = field.label.trim();
        (!listed && !label.is_empty()).then(|| label.to_string())
    }

    /// Finds the field with the same label, because rows may have been added or removed above it.
    fn restore_cursor_by_label(&mut self, visible: &VisibleFields) {
        let Some(label) = self.state.cursor_label.take() else {
            return;
        };
        let has_label = |field: &Field| Self::label_for_cursor(field).as_ref() == Some(&label);
        if let Some(found) = visible.nearest_in_part(self.state.cursor, has_label) {
            self.state.cursor = found;
        }
    }

    fn sync_after_layout(&mut self, app: &App, width: usize, height: usize) {
        let visible = self.visible();
        self.restore_cursor_by_label(&visible);
        let place = self.cursor_place(&visible);
        self.state.cursor = place;
        if let Some(field) = visible.field(place) {
            self.state.cell = self.cursor_cell(field);
            self.state.cursor_label = Self::label_for_cursor(field);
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

impl<F: FieldPageContent> HasKeyClass for FieldPage<F> {
    fn name(&self) -> &'static str {
        self.form.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.form.class()
    }
}

impl<F: FieldPageContent> Page for FieldPage<F> {
    fn drawn(&self, app: &App, width: usize, height: usize) -> PageImage {
        let mut map = Map::default();
        map.mark_place(&self.cursor_field_name());
        PageImage { lines: self.draw(app, width, height).lines, map }
    }

    fn reserved_legend_lines(&self) -> usize {
        self.state.legend_lines
    }

    fn identity(&self) -> &dyn Identity {
        &self.form
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        &mut self.form
    }
}
