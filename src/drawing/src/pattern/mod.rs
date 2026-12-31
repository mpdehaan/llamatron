// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page drawn: the pattern by name with the page's cursor and scroll; what each kind of pattern draws, the
//! grid, the maps, the box under it, the line over it and its scrolling in a module of its own.

pub mod chord_row;
mod drum_rows;
pub mod header;
mod kit;
mod note_cells;
mod note_rows;
pub mod overview;
mod parts;
pub mod roll;
mod roll_rows;
pub mod room;
pub mod rows_map;
pub mod scroll;
pub mod small_map;
mod step_box;

use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::objects::pattern::roll_backdrop::RollBackdrop;
use llamatron_model::pages::opened_from::OpenedFrom;
use llamatron_model::pages::pattern_cursor::{MovedView, PatternCursor};
use llamatron_model::pages::pattern_rows::PatternRows;
use llamatron_model::pages::row_sections::RowSection;

use crate::pattern::scroll::{steps_window, TopRow};

/// How far a pattern's drawing is scrolled: the first step on screen, the highest row on screen, the first row on screen
/// of the box under the grid, and the play head's step the steps on screen follow in place of the cursor's, where they
/// follow the play head (none where they follow the cursor).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PatternScroll {
    pub first_step: usize,
    pub top: TopRow,
    pub first_box_row: usize,
    pub play_head_step: Option<usize>,
}

/// A pattern of the set by name, read on the song of a scope as the track its page was opened from plays it, with its
/// page's cursor, the part of the pattern a person moved the view to, the kit's voice whose hits its lanes show, the
/// section whose box is open under the roll and whether the cursor is in it or in a kit's lanes, the pitches or the
/// sounds of the grid's rows where they are fixed while a note is dragged, what the roll shows behind its notes, and how
/// far it is scrolled: what its drawing is made from.
#[derive(Clone, Copy)]
pub struct PatternDrawing<'a> {
    pub scope: ReadScope<'a>,
    pub name: &'a str,
    pub opened_from: OpenedFrom,
    pub cursor: PatternCursor,
    pub moved: MovedView,
    pub lanes_voice: usize,
    pub open_box: Option<RowSection>,
    pub is_in_box: bool,
    pub fixed_rows: Option<&'a [i64]>,
    pub backdrop: &'a RollBackdrop,
    pub scroll: PatternScroll,
}

impl<'a> PatternDrawing<'a> {
    /// The settings of the pattern's steps.
    #[expect(
        clippy::expect_used,
        reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
    )]
    fn settings(&self) -> PatternRows<'a> {
        PatternRows::new(self.scope, (self.name, self.opened_from))
            .expect("the page's pattern is in the set")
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
