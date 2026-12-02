// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page's cursor: its moves down the settings, inside a tab box, along a row of cells or of buttons,
//! through the tabs and between section headings.

use super::shown::Shown;
use super::{FieldPage, Form, FIRST_SPOT};
use crate::fields::tab_box::{BoxCursor, BoxMove};
use crate::keys::stepping::{stepped_place, Step};
use crate::page_core::app::App;
use crate::widgets::panels::tree_view::heading_from;

impl<F: Form> FieldPage<F> {
    /// Where the cursor stands in the tab box, or None outside it.
    pub(super) fn box_cursor(&self, shown: &Shown) -> Option<BoxCursor> {
        let row = shown.box_place()?;
        let place = self.place(shown);
        if place == row {
            return Some(BoxCursor::Tabs);
        }
        let here = place.checked_sub(row + 1)?;
        (here < shown.box_field_count()).then_some(BoxCursor::Field(here))
    }

    /// Put the cursor at a place of the tab box.
    pub(super) fn put_in_box(&mut self, shown: &Shown, cursor: BoxCursor) {
        let Some(row) = shown.box_place() else {
            return;
        };
        let place = match cursor {
            BoxCursor::Tabs => row,
            BoxCursor::Field(here) => row + 1 + here,
        };
        self.state.put_cursor(place);
    }

    pub(super) fn in_box(&self, shown: &Shown) -> bool {
        matches!(self.box_cursor(shown), Some(BoxCursor::Field(_)))
    }

    // The moves.
    /// Up or Down to the field above or below: inside a tab box by its columns, elsewhere in the page's order.
    pub(super) fn move_cursor(&mut self, app: &App, shown: &Shown, step: Step) {
        if shown.fields.is_empty() {
            return;
        }
        self.state.cell = 0;
        // Inside a tab box Up and Down keep to the cursor's column, to the row of tabs from its head, out from its foot.
        if let Some(BoxCursor::Field(here)) = self.box_cursor(shown) {
            let layout = self.box_layout(app, shown);
            let moved = match step {
                Step::Forward => layout.below(here),
                Step::Back => layout.above(here),
            };
            self.follow_box_move(shown, moved);
            return;
        }
        let Some(row) = shown.box_place() else {
            self.move_in_order(shown, step);
            return;
        };
        let count = shown.box_field_count();
        let place = self.place(shown);
        self.move_in_order(shown, step);
        // Up from under the box comes in at the foot of its first column, not at its last field.
        let came_up_to_box = self.state.cursor == row + count && place > row + count;
        if step == Step::Back && came_up_to_box && count > 0 {
            if let Some(foot) = self.box_layout(app, shown).from_below() {
                self.put_in_box(shown, BoxCursor::Field(foot));
            }
        }
    }

    /// Put the cursor where a move inside the tab box leads: on another of its fields, on its row of tabs, or on what
    /// stands under the box, where anything does.
    fn follow_box_move(&mut self, shown: &Shown, moved: BoxMove) {
        match moved {
            BoxMove::Field(there) => self.put_in_box(shown, BoxCursor::Field(there)),
            BoxMove::Tabs => self.put_in_box(shown, BoxCursor::Tabs),
            BoxMove::Below => {
                let after_box = shown
                    .box_place()
                    .map(|row| row + shown.box_field_count() + 1);
                if let Some(below) = after_box.filter(|below| *below < shown.fields.len()) {
                    self.state.put_cursor(below);
                }
            }
        }
    }

    /// Up or Down in the page's order of fields, buttons stacked one a line counted among them.
    fn move_in_order(&mut self, shown: &Shown, step: Step) {
        let first_button = shown.first_button_place();
        let place = self.place(shown);
        if self.state.stacked_buttons {
            let count = shown.fields.len();
            self.state.put_cursor(stepped_place(place, count, step));
            return;
        }
        if place >= first_button {
            if step == Step::Back && first_button > 0 {
                self.state.put_cursor(first_button - 1);
            }
            return;
        }
        let count = (first_button + 1).min(shown.fields.len());
        self.state.put_cursor(stepped_place(place, count, step));
    }

    /// Left or Right inside a tab box, to the nearest field of the column beside.
    pub(super) fn move_across(&mut self, app: &App, shown: &Shown, step: Step) {
        let Some(BoxCursor::Field(here)) = self.box_cursor(shown) else {
            return;
        };
        let there = self.box_layout(app, shown).beside(here, step);
        self.put_in_box(shown, BoxCursor::Field(there));
    }

    /// Left or Right along the buttons standing in one row.
    pub(super) fn move_along_buttons(&mut self, shown: &Shown, step: Step) {
        let first_button = shown.first_button_place();
        let count = shown.fields.len() - first_button;
        let place = self.place(shown).saturating_sub(first_button);
        self.state
            .put_cursor(first_button + stepped_place(place, count, step));
    }

    /// Left or Right along a row of cells.
    pub(super) fn move_along_cells(&mut self, shown: &Shown, step: Step) {
        let count = shown.fields[self.place(shown)].cells.len();
        let cell = self.state.cell;
        self.state.cell = stepped_place(cell, count, step);
    }

    /// The tab before or after the chosen one, stopping at both ends.
    pub(super) fn step_tab(&self, app: &mut App, shown: &Shown, step: Step) {
        let Some(tab_box) = shown.tab_box() else {
            return;
        };
        let place = stepped_place(shown.chosen, tab_box.tabs.len(), step);
        app.session.chosen_tabs.insert(
            self.form.name().to_string(),
            tab_box.tabs[place].label.clone(),
        );
    }

    /// PgUp or PgDn inside a tab box: the tab before or after, the cursor kept where it stood as near as it can be.
    pub(super) fn page_through_tabs(&mut self, app: &mut App, shown: &Shown, step: Step) {
        // From the row of tabs there is no field to keep the cursor near: it comes in at the tab's first.
        let field = self.box_cursor(shown).and_then(BoxCursor::field);
        let stood = field.map(|here| self.box_layout(app, shown).position(here));
        self.step_tab(app, shown, step);
        self.build(app);
        let after = self.shown();
        if after.box_field_count() == 0 {
            self.put_in_box(&after, BoxCursor::Tabs);
            return;
        }
        let layout = self.box_layout(app, &after);
        let here = stood.map_or(FIRST_SPOT, |spot| layout.like(spot));
        self.put_in_box(&after, BoxCursor::Field(here));
    }

    /// PgUp or PgDn to the section heading before or after the cursor, staying put at either end.
    pub(super) fn jump_section(&mut self, shown: &Shown, step: Step) {
        let place = self.place(shown);
        let headings: Vec<usize> = (0..shown.fields.len())
            .filter(|each| shown.fields[*each].is_heading())
            .collect();
        if let Some(found) = heading_from(&headings, place, step) {
            self.state.put_cursor(found);
        }
    }
}
