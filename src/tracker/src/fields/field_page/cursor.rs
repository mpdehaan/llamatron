// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page's cursor: its moves down the settings, inside a tab box, along a row of cells or of buttons,
//! through the tabs and between section headings.

use super::visible_fields::VisibleFields;
use super::{FieldPage, Form, FIRST_SPOT};
use crate::fields::tab_box::{BoxCursor, BoxMove};
use crate::keys::stepping::{stepped_place, Step};
use crate::page_core::app::App;
use crate::widgets::panels::tree_view::heading_from;

impl<F: Form> FieldPage<F> {
    /// Where the cursor stands in the tab box, or None outside it.
    pub(super) fn box_cursor(&self, visible: &VisibleFields) -> Option<BoxCursor> {
        let row = visible.box_place()?;
        let place = self.cursor_row(visible);
        if place == row {
            return Some(BoxCursor::Tabs);
        }
        let here = place.checked_sub(row + 1)?;
        (here < visible.box_field_count()).then_some(BoxCursor::Field(here))
    }

    /// Put the cursor at a place of the tab box.
    pub(super) fn put_in_box(&mut self, visible: &VisibleFields, cursor: BoxCursor) {
        let Some(row) = visible.box_place() else {
            return;
        };
        let place = match cursor {
            BoxCursor::Tabs => row,
            BoxCursor::Field(here) => row + 1 + here,
        };
        self.state.put_cursor(place);
    }

    pub(super) fn in_box(&self, visible: &VisibleFields) -> bool {
        matches!(self.box_cursor(visible), Some(BoxCursor::Field(_)))
    }

    // The moves.
    /// Up or Down to the field above or below: inside a tab box by its columns, elsewhere in the page's order.
    pub(super) fn move_cursor(&mut self, app: &App, visible: &VisibleFields, step: Step) {
        if visible.fields.is_empty() {
            return;
        }
        self.state.cell = 0;
        // Inside a tab box Up and Down keep to the cursor's column, to the row of tabs from its head, out from its foot.
        if let Some(BoxCursor::Field(here)) = self.box_cursor(visible) {
            let layout = self.box_layout(app, visible);
            let moved = match step {
                Step::Forward => layout.below(here),
                Step::Back => layout.above(here),
            };
            self.follow_box_move(visible, moved);
            return;
        }
        let Some(row) = visible.box_place() else {
            self.move_in_order(visible, step);
            return;
        };
        let count = visible.box_field_count();
        let place = self.cursor_row(visible);
        self.move_in_order(visible, step);
        // Up from under the box comes in at the foot of its first column, not at its last field.
        let came_up_to_box = self.state.cursor == row + count && place > row + count;
        if step == Step::Back && came_up_to_box && count > 0 {
            if let Some(foot) = self.box_layout(app, visible).from_below() {
                self.put_in_box(visible, BoxCursor::Field(foot));
            }
        }
    }

    /// Put the cursor where a move inside the tab box leads: on another of its fields, on its row of tabs, or on what
    /// stands under the box, where anything does.
    fn follow_box_move(&mut self, visible: &VisibleFields, moved: BoxMove) {
        match moved {
            BoxMove::Field(there) => self.put_in_box(visible, BoxCursor::Field(there)),
            BoxMove::Tabs => self.put_in_box(visible, BoxCursor::Tabs),
            BoxMove::Below => {
                let after_box = visible
                    .box_place()
                    .map(|row| row + visible.box_field_count() + 1);
                if let Some(below) = after_box.filter(|below| *below < visible.fields.len()) {
                    self.state.put_cursor(below);
                }
            }
        }
    }

    /// Up or Down in the page's order of fields, buttons stacked one a line counted among them.
    fn move_in_order(&mut self, visible: &VisibleFields, step: Step) {
        let first_button = visible.first_button_place();
        let place = self.cursor_row(visible);
        if self.state.stacked_buttons {
            let count = visible.fields.len();
            self.state.put_cursor(stepped_place(place, count, step));
            return;
        }
        if place >= first_button {
            if step == Step::Back && first_button > 0 {
                self.state.put_cursor(first_button - 1);
            }
            return;
        }
        let count = (first_button + 1).min(visible.fields.len());
        self.state.put_cursor(stepped_place(place, count, step));
    }

    /// Left or Right inside a tab box, to the nearest field of the column beside.
    pub(super) fn move_across(&mut self, app: &App, visible: &VisibleFields, step: Step) {
        let Some(BoxCursor::Field(here)) = self.box_cursor(visible) else {
            return;
        };
        let there = self.box_layout(app, visible).beside(here, step);
        self.put_in_box(visible, BoxCursor::Field(there));
    }

    /// Left or Right along the buttons standing in one row.
    pub(super) fn move_along_buttons(&mut self, visible: &VisibleFields, step: Step) {
        let first_button = visible.first_button_place();
        let count = visible.fields.len() - first_button;
        let place = self.cursor_row(visible).saturating_sub(first_button);
        self.state
            .put_cursor(first_button + stepped_place(place, count, step));
    }

    /// Left or Right along a row of cells.
    pub(super) fn move_along_cells(&mut self, visible: &VisibleFields, step: Step) {
        let count = visible.fields[self.cursor_row(visible)].cells().len();
        let cell = self.state.cell;
        self.state.cell = stepped_place(cell, count, step);
    }

    /// The tab before or after the chosen one, stopping at both ends.
    pub(super) fn step_tab(&self, app: &mut App, visible: &VisibleFields, step: Step) {
        let Some(tab_box) = visible.tab_box() else {
            return;
        };
        let place = stepped_place(visible.chosen, tab_box.tabs.len(), step);
        app.session.chosen_tabs.insert(
            self.form.name().to_string(),
            tab_box.tabs[place].label.clone(),
        );
    }

    /// PgUp or PgDn inside a tab box: the tab before or after, the cursor kept where it stood as near as it can be.
    pub(super) fn page_through_tabs(&mut self, app: &mut App, visible: &VisibleFields, step: Step) {
        // From the row of tabs there is no field to keep the cursor near: it comes in at the tab's first.
        let field = self.box_cursor(visible).and_then(BoxCursor::field);
        let stood = field.map(|here| self.box_layout(app, visible).position(here));
        self.step_tab(app, visible, step);
        self.rebuild(app);
        let after = self.visible();
        if after.box_field_count() == 0 {
            self.put_in_box(&after, BoxCursor::Tabs);
            return;
        }
        let layout = self.box_layout(app, &after);
        let here = stood.map_or(FIRST_SPOT, |spot| layout.like(spot));
        self.put_in_box(&after, BoxCursor::Field(here));
    }

    /// PgUp or PgDn to the section heading before or after the cursor, staying put at either end.
    pub(super) fn jump_section(&mut self, visible: &VisibleFields, step: Step) {
        let place = self.cursor_row(visible);
        let headings: Vec<usize> = (0..visible.fields.len())
            .filter(|each| visible.fields[*each].is_heading())
            .collect();
        if let Some(found) = heading_from(&headings, place, step) {
            self.state.put_cursor(found);
        }
    }
}
