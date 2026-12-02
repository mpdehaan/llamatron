// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page's cursor: its moves down the settings, inside a tab box, along a row of cells or of buttons,
//! through the tabs and between section headings.

use super::visible_fields::{FieldPlace, VisibleFields};
use super::{FieldPage, Form, FIRST_SPOT};
use crate::fields::tab_box::{BoxCursor, BoxMove};
use crate::keys::stepping::{stepped_place, Step};
use crate::page_core::app::App;
use crate::widgets::panels::tree_view::heading_from;

impl<F: Form> FieldPage<F> {
    /// Move Up or Down to the next field. Inside a tab box the move keeps to the cursor's column.
    pub(super) fn move_cursor(&mut self, app: &App, visible: &VisibleFields, step: Step) {
        self.state.cell = 0;
        let place = self.cursor_place(visible);
        if let FieldPlace::InTab(here) = place {
            let layout = self.box_layout(app, visible);
            let moved = match step {
                Step::Forward => layout.below(here),
                Step::Back => layout.above(here),
            };
            self.follow_box_move(visible, moved);
            return;
        }
        let next = visible.step(place, step, self.state.buttons);
        // Up from under the box comes in at the foot of its first column, not at its last field.
        if place.is_under_box() && next.is_in_tab() {
            if let Some(foot) = self.box_layout(app, visible).from_below() {
                self.state.put_cursor(FieldPlace::InTab(foot));
            }
            return;
        }
        self.state.put_cursor(next);
    }

    /// Put the cursor where a move inside the tab box leads. A move out under the box does nothing if nothing is there.
    fn follow_box_move(&mut self, visible: &VisibleFields, moved: BoxMove) {
        let place = match moved {
            BoxMove::Field(there) => Some(FieldPlace::InTab(there)),
            BoxMove::Tabs => Some(FieldPlace::Tabs),
            BoxMove::Below => visible.first_under_box(),
        };
        if let Some(place) = place {
            self.state.put_cursor(place);
        }
    }

    /// Move Left or Right inside a tab box, to the nearest field of the next column.
    pub(super) fn move_across(&mut self, app: &App, visible: &VisibleFields, step: Step) {
        let FieldPlace::InTab(here) = self.cursor_place(visible) else {
            return;
        };
        let there = self.box_layout(app, visible).beside(here, step);
        self.state.put_cursor(FieldPlace::InTab(there));
    }

    /// Move Left or Right along the buttons in a row.
    pub(super) fn move_along_buttons(&mut self, visible: &VisibleFields, step: Step) {
        let FieldPlace::Button(here) = self.cursor_place(visible) else {
            return;
        };
        let there = stepped_place(here, visible.buttons.len(), step);
        self.state.put_cursor(FieldPlace::Button(there));
    }

    /// Move Left or Right along a row of cells.
    pub(super) fn move_along_cells(&mut self, visible: &VisibleFields, step: Step) {
        let row = visible.field(self.cursor_place(visible));
        let count = row.map_or(0, |row| row.cells().len());
        self.state.cell = stepped_place(self.state.cell, count, step);
    }

    /// Choose the previous or next tab, stopping at both ends.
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

    /// Choose the previous or next tab with PgUp or PgDn, keeping the cursor near its position. From the row of tabs,
    /// the cursor goes to the new tab's first field.
    pub(super) fn page_through_tabs(&mut self, app: &mut App, visible: &VisibleFields, step: Step) {
        let cursor = self.cursor_place(visible).box_cursor();
        let field = cursor.and_then(BoxCursor::field);
        let stood = field.map(|here| self.box_layout(app, visible).position(here));
        self.step_tab(app, visible, step);
        self.rebuild(app);
        let after = self.visible();
        if after.in_tab.is_empty() {
            self.state.put_cursor(FieldPlace::Tabs);
            return;
        }
        let layout = self.box_layout(app, &after);
        let here = stood.map_or(FIRST_SPOT, |spot| layout.like(spot));
        self.state.put_cursor(FieldPlace::InTab(here));
    }

    /// Move to the previous or next section heading, if there is one.
    pub(super) fn jump_section(&mut self, visible: &VisibleFields, step: Step) {
        let place = self.cursor_place(visible);
        let headings = visible.places_where(|field| field.is_heading());
        if let Some(heading) = heading_from(&headings, place, step) {
            self.state.put_cursor(heading);
        }
    }
}
