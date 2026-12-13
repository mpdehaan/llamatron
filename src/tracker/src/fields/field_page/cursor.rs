// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves the cursor on a settings page.

use super::visible_fields::{FieldPlace, VisibleFields};
use super::{FieldPage, FieldPageContent, FIRST_FIELD};
use crate::fields::tab_box::{BoxCursor, BoxMove};
use crate::keys::stepping::{stepped_place, StepWay};
use crate::prelude::*;
use crate::widgets::panels::tree_view::heading_from;

impl<F: FieldPageContent> FieldPage<F> {
    pub(super) fn move_cursor(&mut self, app: &App, visible: &VisibleFields, step: StepWay) {
        self.state.cell = 0;
        let place = self.cursor_place(visible);
        if let FieldPlace::InTab(here) = place {
            let layout = self.box_layout(app, visible);
            let box_move = match step {
                StepWay::Forward => layout.below(here),
                StepWay::Back => layout.above(here),
            };
            self.follow_box_move(visible, box_move);
            return;
        }
        let next = visible.step(place, step, self.state.buttons);
        // Coming up from under the box goes to the bottom of the first column, not to the last
        // field.
        if place.is_under_box() && next.is_in_tab() {
            if let Some(foot) = self.box_layout(app, visible).entry_from_below() {
                self.state.put_cursor(FieldPlace::InTab(foot));
            }
            return;
        }
        self.state.put_cursor(next);
    }

    fn follow_box_move(&mut self, visible: &VisibleFields, box_move: BoxMove) {
        let place = match box_move {
            BoxMove::Field(there) => Some(FieldPlace::InTab(there)),
            BoxMove::Tabs => Some(FieldPlace::Tabs),
            BoxMove::Below => visible.first_under_box(),
        };
        if let Some(place) = place {
            self.state.put_cursor(place);
        }
    }

    pub(super) fn move_across(&mut self, app: &App, visible: &VisibleFields, step: StepWay) {
        let FieldPlace::InTab(here) = self.cursor_place(visible) else {
            return;
        };
        let there = self.box_layout(app, visible).beside(here, step);
        self.state.put_cursor(FieldPlace::InTab(there));
    }

    /// Goes to the top of the column after the cursor's, as from a tree's node into its panel.
    pub(super) fn move_into_next_column(&mut self, app: &App, visible: &VisibleFields) {
        let FieldPlace::InTab(here) = self.cursor_place(visible) else {
            return;
        };
        let there = self.box_layout(app, visible).head_of_next_column(here);
        self.state.put_cursor(FieldPlace::InTab(there));
    }

    pub(super) fn move_along_buttons(&mut self, visible: &VisibleFields, step: StepWay) {
        let FieldPlace::Button(here) = self.cursor_place(visible) else {
            return;
        };
        let there = stepped_place(here, visible.buttons.len(), step);
        self.state.put_cursor(FieldPlace::Button(there));
    }

    pub(super) fn move_along_cells(&mut self, visible: &VisibleFields, step: StepWay) {
        let row = visible.field(self.cursor_place(visible));
        let count = row.map_or(0, |row| row.cells().len());
        self.state.cell = stepped_place(self.state.cell, count, step);
    }

    pub(super) fn step_tab(&self, app: &mut App, visible: &VisibleFields, step: StepWay) {
        let Some(tab_box) = visible.tab_box() else {
            return;
        };
        let place = stepped_place(visible.chosen, tab_box.tabs.len(), step);
        app.session
            .chosen_tabs
            .insert(self.form.name().to_string(), tab_box.tabs[place].label.clone());
    }

    pub(super) fn page_through_tabs(
        &mut self,
        app: &mut App,
        visible: &VisibleFields,
        step: StepWay,
    ) {
        let cursor = self.cursor_place(visible).box_cursor();
        let field = cursor.and_then(BoxCursor::field);
        let old_position = field.map(|here| self.box_layout(app, visible).position(here));
        self.step_tab(app, visible, step);
        self.rebuild(app);
        let after = self.visible();
        if after.in_tab.is_empty() {
            self.state.put_cursor(FieldPlace::Tabs);
            return;
        }
        let layout = self.box_layout(app, &after);
        let here = old_position.map_or(FIRST_FIELD, |position| layout.closest_field(position));
        self.state.put_cursor(FieldPlace::InTab(here));
    }

    pub(super) fn jump_section(&mut self, visible: &VisibleFields, step: StepWay) {
        let place = self.cursor_place(visible);
        let headings = visible.places_where(|field| field.is_heading());
        if let Some(heading) = heading_from(&headings, place, step) {
            self.state.put_cursor(heading);
        }
    }
}
