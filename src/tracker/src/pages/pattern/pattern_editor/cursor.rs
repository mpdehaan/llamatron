// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves the pattern editor's cursors by key.

use llamatron_session::pattern_page::roll::Roll;
use llamatron_session::pattern_page::rows::RowName;

use super::PatternEditor;
use crate::keys::stepping::{stepped_place, ArrowDirection, StepWay};
use crate::prelude::*;
use crate::widgets::panels::tree_view::heading_from;

impl PatternEditor {
    pub(super) fn move_rows(&mut self, app: &App, key: &str) {
        let Some(direction) = ArrowDirection::of_key(key) else {
            return;
        };
        if direction.is_vertical() {
            let count = self.page(app).rows().reachable_rows().len();
            self.view.go_to_row(stepped_place(self.view.row(), count, direction.step()));
        } else {
            let count = self.page(app).step_count();
            self.view.go_to_step(stepped_place(self.view.step(), count, direction.step()));
        }
    }

    pub(super) fn jump_to_end(&mut self, app: &App, step: StepWay) {
        let last = self.page(app).step_count().saturating_sub(1);
        self.view.go_to_step(match step {
            StepWay::Back => 0,
            StepWay::Forward => last,
        });
    }

    pub(super) fn jump_section(&mut self, app: &App, step: StepWay) {
        let rows = self.page(app).rows();
        let headings: Vec<usize> = rows
            .reachable_rows()
            .iter()
            .enumerate()
            .filter(|(_, row)| matches!(row, RowName::Section(_)))
            .map(|(place, _)| place)
            .collect();
        if let Some(found) = heading_from(&headings, self.view.row(), step) {
            self.view.go_to_row(found);
        }
    }

    pub(super) fn move_roll(&mut self, app: &App, key: &str) {
        let Some(direction) = ArrowDirection::of_key(key) else {
            return;
        };
        let roll = Roll::of(&app.session.document, &self.name);
        let rows = roll.rows();
        let pitch = self.view.cursor_pitch(&roll, &rows);
        if direction.is_vertical() {
            let place = rows.iter().position(|row| *row == pitch).unwrap_or(0);
            let moved = stepped_place(place, rows.len(), direction.step());
            self.view.go_to_pitch(rows.get(moved).copied());
        } else {
            let count = self.page(app).step_count();
            self.view.go_to_step(stepped_place(self.view.step(), count, direction.step()));
        }
    }
}
