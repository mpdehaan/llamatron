// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's view: a grid of hits, a row a voice, over the lanes of the voice under the cursor.

mod drawing;
pub mod edits;

use llamatron_drawing::geometry::Size;
use llamatron_drawing::viewport::ScrollingList;
use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_model::objects::pattern::kit_rows::{kit_rows, KitRow};

use crate::pattern_page::{PatternPage, PatternView};

/// The velocity of the first hit that a person puts in.
const STARTING_VELOCITY: i64 = 100;
/// The page's lines besides its voices: the settings, the step numbers and the rules around them, and the lanes and
/// their rules.
const LINES_AROUND_VOICES: usize = 9;

/// The voice under the cursor is counted from the bottom of the grid, and the first line shown from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitCursor {
    voice: usize,
    first_line: usize,
    lane: KitLane,
    part: KitFocus,
    velocity: i64,
}

/// The part of the page that has the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitFocus {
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

impl KitCursor {
    /// The voice under the cursor, counted from the bottom of the grid.
    pub fn voice(&self) -> usize {
        self.voice
    }

    pub fn lane(&self) -> KitLane {
        self.lane
    }

    pub fn part(&self) -> KitFocus {
        self.part
    }

    /// The velocity a hit a person puts in starts at: the last one stepped to.
    pub fn velocity(&self) -> i64 {
        self.velocity
    }

    /// Put the cursor on a voice, counted from the bottom of the grid.
    pub fn go_to_voice(&mut self, voice: usize) {
        self.voice = voice;
    }

    /// Put the cursor on a lane.
    pub fn go_to_lane(&mut self, lane: KitLane) {
        self.lane = lane;
    }

    /// Keep a velocity stepped to for the next hit put in.
    pub fn keep_velocity(&mut self, velocity: i64) {
        self.velocity = velocity;
    }

    /// The lane whose number `[` and `]` step.
    pub fn stepped_lane(&self) -> KitLane {
        match self.part {
            KitFocus::Voices => KitLane::Velocity,
            KitFocus::Lanes => self.lane,
        }
    }

    /// Put the cursor on the voices or on the lanes.
    pub fn go_to_part(&mut self, part: KitFocus) {
        self.part = part;
    }

    pub fn switch_part(&mut self) {
        self.part = match self.part {
            KitFocus::Voices => KitFocus::Lanes,
            KitFocus::Lanes => KitFocus::Voices,
        };
    }
}

/// How many of a kit's voices fit in a height.
fn visible_voices(height: usize) -> usize {
    height.saturating_sub(LINES_AROUND_VOICES).max(1)
}

/// The line of a voice, or the voice of a line: the first voice is on the last line.
pub fn voice_line(voice: usize, count: usize) -> usize {
    count.saturating_sub(voice + 1)
}

impl PatternPage<'_> {
    pub fn kit_rows(&self) -> Vec<KitRow> {
        kit_rows(self.document.scope(), self.name, self.opened_track)
    }

    pub fn voice_count(&self) -> usize {
        self.kit_rows().len()
    }

    /// The voice under the cursor.
    pub fn kit_row(&self) -> KitRow {
        let mut rows = self.kit_rows();
        let place = self.view.kit.voice.min(rows.len() - 1);
        rows.swap_remove(place)
    }

    /// The hit of the voice and the step under the cursor.
    pub fn hit(&self) -> Option<KitHit> {
        let pattern = self.document.setlist().pattern(self.name)?;
        let sound = self.kit_row().sound;
        pattern.hits().at(sound, self.cursor_step())
    }

    fn voices_window(&self, height: usize) -> ScrollingList {
        let count = self.voice_count();
        ScrollingList {
            item_count: count,
            visible_count: visible_voices(height),
            previous_first: self.view.kit.first_line,
            cursor: voice_line(self.view.kit.voice, count),
        }
    }

    pub(super) fn scroll_kit_to_cursor(&self, view: &mut PatternView, body: Size) {
        view.kit.voice = self.view.kit.voice.min(self.voice_count().saturating_sub(1));
        let page = PatternPage { view: &*view, ..*self };
        let first_line = page.voices_window(body.height).visible_items().start;
        let shown = page.kit_widths().steps_across(body.width);
        let (first, _) = page.view.window_of_steps(page.step_count(), shown);
        view.kit.first_line = first_line;
        view.first_step = first;
    }
}
