// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a kit pattern's grid: where they act.

mod edits;

use llamatron_session::pattern_page::kit::lane::KitLane;
use llamatron_session::pattern_page::kit::KitFocus;

use super::PatternEditor;
use crate::prelude::*;

impl PatternEditor {
    pub(super) fn on_voices(&self, _app: &App) -> bool {
        self.view.kit().part() == KitFocus::Voices
    }

    pub(super) fn on_hit(&self, app: &App) -> bool {
        self.on_voices(app) && self.page(app).hit().is_some()
    }

    pub(super) fn on_lanes(&self, app: &App) -> bool {
        !self.on_voices(app)
    }

    pub(super) fn on_lane_toggle(&self, app: &App) -> bool {
        self.on_lanes(app)
            && self.view.kit().lane() == KitLane::Accent
            && self.page(app).hit().is_some()
    }

    pub(super) fn on_lane_number(&self, app: &App) -> bool {
        self.on_lanes(app)
            && self.view.kit().lane() != KitLane::Accent
            && self.page(app).hit().is_some()
    }

    pub(super) fn on_hit_number(&self, app: &App) -> bool {
        self.on_hit(app) || self.on_lane_number(app)
    }

    pub(super) fn on_chance(&self, app: &App) -> bool {
        self.on_lanes(app)
            && self.view.kit().lane() == KitLane::Chance
            && self.page(app).hit().is_some_and(|hit| hit.chance.is_some())
    }
}

#[cfg(test)]
mod tests;
