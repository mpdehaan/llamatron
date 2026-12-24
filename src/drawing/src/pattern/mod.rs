// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page drawn: the pattern by name with the page's cursor and scroll, and the width of its labels, which
//! every view of it shares; each view, the line over it and its scrolling in a module of its own.

pub mod chord_row;
pub mod header;
pub mod kit;
pub mod overview;
pub mod roll;
pub mod scroll;
pub mod steps;

use std::collections::BTreeSet;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::roll_backdrop::RollBackdrop;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::pages::pattern_cursor::{MovedView, PatternCursor};
use llamatron_model::pages::pattern_rows::PatternRows;
use llamatron_model::pages::row_sections::RowSection;

use crate::pattern::scroll::{steps_window, RollTop};
use crate::pattern::steps::StepsGrid;
use crate::text::cell_width;
use crate::LABEL_GAP;

/// How far a pattern's drawing is scrolled: the first step on screen, which the roll and the steps share, the roll's
/// highest row on screen, a kit's first line of voices on screen, and the play head's step the steps on screen follow in
/// place of the cursor's, where they follow the play head (none where they follow the cursor).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PatternScroll {
    pub first_step: usize,
    pub roll_top: RollTop,
    pub first_line: usize,
    pub play_head_step: Option<usize>,
}

/// A pattern of the set by name, read on the song of a scope, with its page's cursor, the part of the pattern a person
/// moved the view to, the kit's voice whose hits its lanes show, the steps' sections open, the pitches of the roll's rows where they are fixed while a note is dragged, and
/// what the roll shows behind its notes, and how far it is scrolled: what each of its views draws.
#[derive(Clone, Copy)]
pub struct PatternDrawing<'a> {
    pub scope: ReadScope<'a>,
    pub name: &'a str,
    pub cursor: PatternCursor,
    pub moved: MovedView,
    pub lanes_voice: usize,
    pub open: &'a BTreeSet<RowSection>,
    pub fixed_rows: Option<&'a [i64]>,
    pub backdrop: &'a RollBackdrop,
    pub scroll: PatternScroll,
}

impl<'a> PatternDrawing<'a> {
    /// The pattern's rows, with the sections open.
    #[expect(
        clippy::expect_used,
        reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
    )]
    pub fn rows(&self) -> PatternRows<'a> {
        PatternRows::new(self.scope, (self.name, None), self.open)
            .expect("the page's pattern is in the set")
    }

    /// The pattern as the piano roll shows it.
    pub fn roll(&self) -> Roll<'a> {
        Roll::of(self.scope, self.name).over(self.backdrop)
    }

    /// The width of the labels of the steps' rows and the roll, the gap after them counted, so that both views line up.
    pub fn label_width(&self, rows: &PatternRows<'_>, roll: &Roll<'_>) -> usize {
        let rows_width = StepsGrid { rows }.widest_label();
        if roll.pattern.get(&TRACK_TYPE) == TrackType::Kit {
            return rows_width;
        }
        let roll_width = roll.widest_row_labels().iter().map(|label| cell_width(label)).max();
        rows_width.max(roll_width.unwrap_or(0) + LABEL_GAP)
    }

    /// The cursor's step, held to the last of a count of steps.
    fn cursor_step(&self, count: usize) -> usize {
        self.cursor.step.min(count.saturating_sub(1))
    }

    /// The first step on screen and the step after the last, of a count of steps with room for a number of them: from
    /// the step a person moved the view to, else scrolled only as far as shows the play head's step where the steps
    /// follow it, else the cursor's.
    fn shown_steps(&self, count: usize, shown: usize) -> (usize, usize) {
        let (first, followed) = match self.moved.first_step {
            Some(first) => (first, first),
            None => {
                let cursor = self.scroll.play_head_step.unwrap_or(self.cursor.step);
                (self.scroll.first_step, cursor)
            }
        };
        let steps = steps_window(count, shown, first, followed);
        (steps.start, steps.end)
    }
}
