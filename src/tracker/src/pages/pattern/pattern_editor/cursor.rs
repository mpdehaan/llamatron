// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Moves the pattern editor's cursors by key, as the session moves them.

use llamatron_session::pattern_page::moves::PatternMove;

use super::PatternEditor;
use crate::keys::stepping::{ArrowDirection, StepWay};
use crate::prelude::*;

impl PatternEditor {
    /// The view shown with its cursor moved by an arrow.
    pub(super) fn move_by_arrow(&mut self, app: &App, key: &str) {
        let way = match ArrowDirection::of_key(key) {
            Some(ArrowDirection::Up) => PatternMove::Up,
            Some(ArrowDirection::Down) => PatternMove::Down,
            Some(ArrowDirection::Left) => PatternMove::Left,
            Some(ArrowDirection::Right) => PatternMove::Right,
            None => return,
        };
        self.move_cursor(app, way);
    }

    pub(super) fn jump_to_end(&mut self, app: &App, step: StepWay) {
        let way = match step {
            StepWay::Back => PatternMove::FirstStep,
            StepWay::Forward => PatternMove::LastStep,
        };
        self.move_cursor(app, way);
    }

    pub(super) fn jump_section(&mut self, app: &App, step: StepWay) {
        let way = match step {
            StepWay::Back => PatternMove::SectionBefore,
            StepWay::Forward => PatternMove::SectionAfter,
        };
        self.move_cursor(app, way);
    }

    fn move_cursor(&mut self, app: &App, way: PatternMove) {
        self.view = self.page(app).moved(way);
    }
}
