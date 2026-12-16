// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's view: a grid of hits, a row a voice, over the lanes of the voice under the cursor.

pub mod edits;

use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_model::objects::pattern::kit_rows::{kit_rows, KitRow};

use crate::pattern_page::PatternPage;

/// The velocity of the first hit that a person puts in.
const STARTING_VELOCITY: i64 = 100;

/// The voice under the cursor, counted from the bottom of the grid, the lane under it, the part of the page the cursor
/// is in, and the velocity the next hit put in starts at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitCursor {
    voice: usize,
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

impl PatternPage<'_> {
    pub fn kit_rows(&self) -> Vec<KitRow> {
        kit_rows(self.document.scope(), self.name, None)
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
}
