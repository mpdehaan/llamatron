// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a kit pattern's grid: where they act, and how they move its cursor.

mod edits;

use llamatron_session::pattern_page::kit::lane::{KitLane, LANES};
use llamatron_session::pattern_page::kit::{voice_line, KitFocus};

use super::PatternEditor;
use crate::keys::stepping::{stepped_place, ArrowDirection};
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

    pub(super) fn move_in_kit(&mut self, app: &App, key: &str) {
        let Some(direction) = ArrowDirection::of_key(key) else {
            return;
        };
        let step = direction.step();
        if !direction.is_vertical() {
            let count = self.page(app).step_count();
            self.view.go_to_step(stepped_place(self.view.step(), count, step));
            return;
        }
        match self.view.kit().part() {
            KitFocus::Voices => {
                let count = self.page(app).voice_count();
                let line = voice_line(self.view.kit().voice(), count);
                self.view
                    .kit_mut()
                    .go_to_voice(voice_line(stepped_place(line, count, step), count));
            }
            KitFocus::Lanes => {
                let lane = self.view.kit().lane().index();
                self.view.kit_mut().go_to_lane(LANES[stepped_place(lane, LANES.len(), step)]);
            }
        }
    }
}

#[cfg(test)]
mod tests;
