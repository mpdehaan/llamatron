// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's view of a kit pattern: a grid of hits, a row a voice, over the lanes of the voice under the cursor.

mod drawing;
mod edits;
mod lane;

use llamatron_model::objects::kit_hits::KitHit;
use llamatron_session::music::kit_rows::{kit_rows, KitRow};

use self::lane::{KitLane, LANES};
use super::PatternEditor;
use crate::keys::stepping::{stepped_place, ArrowDirection};
use crate::prelude::*;
use crate::widgets::viewport::ScrollingList;

/// The velocity of the first hit that a person puts in.
const STARTING_VELOCITY: i64 = 100;
/// The page's lines besides its voices: the settings, the step numbers and the rules around them, and the lanes and
/// their rules.
const LINES_AROUND_VOICES: usize = 9;

/// The voice under the cursor is counted from the bottom of the grid, and the first line shown from the top.
pub(super) struct KitCursor {
    voice: usize,
    first_line: usize,
    lane: KitLane,
    part: KitFocus,
    velocity: i64,
}

/// The part of the page that has the cursor.
#[derive(Clone, Copy, PartialEq, Eq)]
enum KitFocus {
    Voices,
    Lanes,
}

impl Default for KitCursor {
    fn default() -> KitCursor {
        KitCursor {
            voice: 0,
            first_line: 0,
            lane: KitLane::Velocity,
            part: KitFocus::Voices,
            velocity: STARTING_VELOCITY,
        }
    }
}

/// How many of a kit's voices fit in a height.
fn visible_voices(height: usize) -> usize {
    height.saturating_sub(LINES_AROUND_VOICES).max(1)
}

/// The line of a voice, or the voice of a line: the first voice is on the last line.
fn voice_line(voice: usize, count: usize) -> usize {
    count.saturating_sub(voice + 1)
}

impl PatternEditor {
    fn kit_rows(&self, app: &App) -> Vec<KitRow> {
        kit_rows(&app.session.document, &self.name, self.opened_track.as_deref())
    }

    pub(super) fn voice_count(&self, app: &App) -> usize {
        self.kit_rows(app).len()
    }

    /// The voice under the cursor.
    fn kit_row(&self, app: &App) -> KitRow {
        let mut rows = self.kit_rows(app);
        let place = self.kit.voice.min(rows.len() - 1);
        rows.swap_remove(place)
    }

    /// The hit of the voice and the step under the cursor.
    fn hit(&self, app: &App) -> Option<KitHit> {
        let pattern = app.session.document.setlist().pattern(&self.name)?;
        let sound = self.kit_row(app).sound;
        pattern.hits().at(sound, self.cursor_step(app))
    }

    pub(super) fn on_voices(&self, _app: &App) -> bool {
        self.kit.part == KitFocus::Voices
    }

    pub(super) fn on_hit(&self, app: &App) -> bool {
        self.on_voices(app) && self.hit(app).is_some()
    }

    pub(super) fn on_lanes(&self, app: &App) -> bool {
        !self.on_voices(app)
    }

    pub(super) fn on_lane_toggle(&self, app: &App) -> bool {
        self.on_lanes(app) && self.kit.lane == KitLane::Accent && self.hit(app).is_some()
    }

    pub(super) fn on_lane_number(&self, app: &App) -> bool {
        self.on_lanes(app) && self.kit.lane != KitLane::Accent && self.hit(app).is_some()
    }

    pub(super) fn on_hit_number(&self, app: &App) -> bool {
        self.on_hit(app) || self.on_lane_number(app)
    }

    pub(super) fn on_chance(&self, app: &App) -> bool {
        self.on_lanes(app)
            && self.kit.lane == KitLane::Chance
            && self.hit(app).is_some_and(|hit| hit.chance.is_some())
    }

    /// The lane whose number `[` and `]` step.
    fn stepped_lane(&self) -> KitLane {
        match self.kit.part {
            KitFocus::Voices => KitLane::Velocity,
            KitFocus::Lanes => self.kit.lane,
        }
    }

    pub(super) fn switch_part(&mut self) {
        self.kit.part = match self.kit.part {
            KitFocus::Voices => KitFocus::Lanes,
            KitFocus::Lanes => KitFocus::Voices,
        };
    }

    pub(super) fn move_in_kit(&mut self, app: &App, key: &str) {
        let Some(direction) = ArrowDirection::of_key(key) else {
            return;
        };
        let step = direction.step();
        if !direction.is_vertical() {
            self.step = stepped_place(self.step, self.step_count(app), step);
            return;
        }
        match self.kit.part {
            KitFocus::Voices => {
                let count = self.voice_count(app);
                let line = voice_line(self.kit.voice, count);
                self.kit.voice = voice_line(stepped_place(line, count, step), count);
            }
            KitFocus::Lanes => {
                let lane = self.kit.lane.index();
                self.kit.lane = LANES[stepped_place(lane, LANES.len(), step)];
            }
        }
    }

    fn voices_window(&self, app: &App, height: usize) -> ScrollingList {
        let count = self.voice_count(app);
        ScrollingList {
            item_count: count,
            visible_count: visible_voices(height),
            previous_first: self.kit.first_line,
            cursor: voice_line(self.kit.voice, count),
        }
    }

    pub(super) fn scroll_kit_to_cursor(&mut self, app: &App, width: usize, height: usize) {
        self.kit.voice = self.kit.voice.min(self.voice_count(app).saturating_sub(1));
        self.kit.first_line = self.voices_window(app, height).visible_items().start;
        let shown = self.kit_widths(app).steps_across(width);
        let (first, _) = self.window_of_steps(self.step_count(app), shown);
        self.first_step = first;
    }
}

#[cfg(test)]
mod tests;
