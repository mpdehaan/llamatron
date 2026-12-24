// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The address of the place a pattern's page has its cursor, and of the part of the pattern a person moved the view to,
//! which the session moves and the drawing draws.

use crate::objects::pattern::kit_lanes::KitLane;

/// The row of a kit's grid the cursor is on: a voice, counted from the bottom of the grid, or a lane under the voice
/// it shows the hits of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitCursorRow {
    Voice(usize),
    Lane { voice: usize, lane: KitLane },
}

impl KitCursorRow {
    /// The voice under the cursor, or whose hits the lanes show.
    pub fn voice(self) -> usize {
        match self {
            KitCursorRow::Voice(voice) | KitCursorRow::Lane { voice, .. } => voice,
        }
    }

    /// The lane under the cursor; none on a voice.
    pub fn lane(self) -> Option<KitLane> {
        match self {
            KitCursorRow::Voice(_) => None,
            KitCursorRow::Lane { lane, .. } => Some(lane),
        }
    }

    /// The lane whose number `[` and `]` step: on a voice its hit's velocity.
    pub fn stepped_lane(self) -> KitLane {
        self.lane().unwrap_or(KitLane::Velocity)
    }
}

/// Where a pattern's page has its cursor: the step, the steps' row by its place among the rows reachable, the piano
/// roll's pitch (none for the pattern's first note), and the kit's row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternCursor {
    pub step: usize,
    pub row: usize,
    pub pitch: Option<i64>,
    pub kit: KitCursorRow,
}

/// The part of a pattern a person moved the view of its drawing to, the cursor staying: the piano roll's highest row on
/// screen, by its pitch, and a kit's, by its line from the top of its voices, each none where the view shows the
/// cursor's row; and the first step on screen, none where the view shows the cursor's step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MovedView {
    pub top_pitch: Option<i64>,
    pub top_voice_line: Option<usize>,
    pub first_step: Option<usize>,
}

/// On the first step, the first row, the pattern's first note and the kit's bottom voice.
impl Default for PatternCursor {
    fn default() -> PatternCursor {
        PatternCursor { step: 0, row: 0, pitch: None, kit: KitCursorRow::Voice(0) }
    }
}
