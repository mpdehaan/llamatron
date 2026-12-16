// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page drawn: the pattern by name with the page's cursor and scroll, and the width of its labels, which
//! every view of it shares; each view, its header and its scrolling in a module of its own.

pub mod header;
pub mod kit;
pub mod roll;
pub mod scroll;
pub mod steps;

use std::collections::BTreeSet;

use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::pages::pattern_rows::PatternRows;
use llamatron_model::pages::row_sections::RowSection;

use crate::pattern::scroll::steps_window;
use crate::pattern::steps::StepsGrid;
use crate::text::cell_width;
use crate::LABEL_GAP;

/// The row of a kit's grid the cursor is on: a voice, counted from the bottom of the grid, or a lane under the voice
/// it shows the hits of. A type of the drawing's own, since the drawing sits below the session, whose cursor keeps the
/// lane and the part the cursor is in apart.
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
}

/// Where a pattern's page has its cursor, as the drawing reads it: the step, the steps' row by its place among the rows
/// reachable, the roll's pitch (none for the pattern's first note), the kit's row, and the steps' sections open. A type
/// of the drawing's own, since the drawing sits below the session and cannot name the session's view.
#[derive(Clone, Copy)]
pub struct PatternCursor<'a> {
    pub step: usize,
    pub row: usize,
    pub pitch: Option<i64>,
    pub kit: KitCursorRow,
    pub open: &'a BTreeSet<RowSection>,
}

/// How far a pattern's drawing is scrolled: the first step on screen, which the roll and the steps share, the roll's
/// highest pitch on screen (none until the roll first places it), and a kit's first line of voices on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PatternScroll {
    pub first_step: usize,
    pub top_pitch: Option<i64>,
    pub first_line: usize,
}

/// A pattern of the set by name, read on the song of a scope, with its page's cursor and scroll: what each of its views
/// draws.
#[derive(Clone, Copy)]
pub struct PatternDrawing<'a> {
    pub scope: ReadScope<'a>,
    pub name: &'a str,
    pub cursor: PatternCursor<'a>,
    pub scroll: PatternScroll,
}

impl<'a> PatternDrawing<'a> {
    /// The pattern's rows, with the sections open.
    #[expect(
        clippy::expect_used,
        reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
    )]
    pub fn rows(&self) -> PatternRows<'a> {
        PatternRows::new(self.scope, (self.name, None), self.cursor.open)
            .expect("the page's pattern is in the set")
    }

    /// The pattern as the piano roll shows it.
    pub fn roll(&self) -> Roll<'a> {
        Roll::of(self.scope, self.name)
    }

    /// The width of the labels of the steps and the roll, the gap after them counted, so that both views line up.
    pub fn label_width(&self, roll: &Roll<'_>) -> usize {
        let rows_width = StepsGrid { rows: &self.rows() }.widest_label();
        if roll.pattern.is_drum() {
            return rows_width;
        }
        let roll_width = roll.widest_row_labels().iter().map(|label| cell_width(label)).max();
        rows_width.max(roll_width.unwrap_or(0) + LABEL_GAP)
    }

    /// The cursor's step, held to the last of a count of steps.
    fn cursor_step(&self, count: usize) -> usize {
        self.cursor.step.min(count.saturating_sub(1))
    }

    /// The first step on screen and the step after the last, of a count of steps with room for a number of them,
    /// scrolled only to keep the cursor's step in sight.
    fn shown_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let steps = steps_window(count, shown, self.scroll.first_step, self.cursor.step);
        (steps.start, steps.end)
    }
}
