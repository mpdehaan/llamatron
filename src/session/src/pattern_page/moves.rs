// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern page's three grids as the cursor moves over them, each declaring its lines: the steps' rows reachable with
//! their sections, the roll's pitches, and a kit's voices from the top over the lanes of the voice under the cursor.

use llamatron_model::objects::pattern::kit_lanes::LANES;
use llamatron_model::objects::pattern::kit_rows::voice_line;
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::pages::pattern_cursor::{KitCursorRow, PatternCursor};
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_model::pages::row_sections::RowSection;

use crate::navigation::focus::Focus;
use crate::navigation::grid::{Grid, GridMove, GridPlace};
use crate::pattern_page::{PatternPage, PatternShown, PatternView};

/// The steps, a line a row reachable, a section's heading among them.
struct StepsLines<'a>(PatternPage<'a>);

/// The piano roll, a line a pitch.
struct RollLines<'a>(PatternPage<'a>);

/// A kit's grid, its voices one column with the lanes under them (1492 A): a line a voice, from the top, then a line
/// a lane of the voice under the cursor.
struct KitLines<'a>(PatternPage<'a>);

impl Grid for StepsLines<'_> {
    type Cursor = PatternCursor;

    fn step_count(&self) -> usize {
        self.0.step_count()
    }

    fn line_count(&self) -> usize {
        self.0.rows().reachable_rows().len()
    }

    fn place(&self) -> GridPlace {
        let line = self.0.view.row().min(self.line_count().saturating_sub(1));
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        PatternCursor { step: place.step, row: place.line, ..self.0.view.cursor() }
    }

    fn section_line(&self, by: isize) -> Option<usize> {
        let row = self.0.view.row();
        let rows = self.0.rows().reachable_rows();
        let is_heading = |place: &usize| matches!(rows[*place], RowName::Section(_));
        if by < 0 {
            (0..row.min(rows.len())).rev().find(is_heading)
        } else {
            (row + 1..rows.len()).find(is_heading)
        }
    }
}

impl RollLines<'_> {
    /// The roll's pitches, from the top.
    fn pitches(&self) -> Vec<i64> {
        Roll::of(self.0.document.scope(), self.0.name).rows()
    }
}

impl Grid for RollLines<'_> {
    type Cursor = PatternCursor;

    fn step_count(&self) -> usize {
        self.0.step_count()
    }

    fn line_count(&self) -> usize {
        self.pitches().len()
    }

    fn place(&self) -> GridPlace {
        let roll = Roll::of(self.0.document.scope(), self.0.name);
        let pitches = roll.rows();
        let pitch = roll.cursor_pitch(self.0.view.pitch(), &pitches);
        let line = pitches.iter().position(|each| *each == pitch).unwrap_or(0);
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        let pitch = self.pitches().get(place.line).copied();
        PatternCursor { step: place.step, pitch, ..self.0.view.cursor() }
    }
}

impl Grid for KitLines<'_> {
    type Cursor = PatternCursor;

    fn step_count(&self) -> usize {
        self.0.step_count()
    }

    fn line_count(&self) -> usize {
        self.0.voice_count() + LANES.len()
    }

    fn place(&self) -> GridPlace {
        let count = self.0.voice_count();
        let line = match self.0.view.kit() {
            KitCursorRow::Voice(voice) => voice_line(voice.min(count - 1), count),
            KitCursorRow::Lane { lane, .. } => count + lane.index(),
        };
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        let count = self.0.voice_count();
        let kit = match place.line.checked_sub(count) {
            None => KitCursorRow::Voice(voice_line(place.line, count)),
            Some(lane) => {
                KitCursorRow::Lane { voice: self.0.view.kit().voice(), lane: LANES[lane] }
            }
        };
        PatternCursor { step: place.step, kit, ..self.0.view.cursor() }
    }
}

impl PatternPage<'_> {
    /// The view with its cursor moved over the grid the page shows; none where the cursor stands at its edge that way.
    pub fn moved(&self, way: GridMove) -> Option<PatternView> {
        let page = *self;
        let cursor = match self.shown() {
            PatternShown::Steps => StepsLines(page).moved(way),
            PatternShown::PianoRoll => RollLines(page).moved(way),
            PatternShown::KitGrid => KitLines(page).moved(way),
        }?;
        let mut view = self.view.clone();
        view.go_to(cursor);
        Some(view)
    }

    /// What the cursor is on in the page's grid: the steps' section heading its row is, else a cell of the grid.
    pub fn focus(&self) -> Focus {
        match self.rows().reachable_row(self.view.row()) {
            (_, RowName::Section(word)) if self.shown() == PatternShown::Steps => {
                RowSection::named(word).map_or(Focus::GridCell, Focus::Section)
            }
            _ => Focus::GridCell,
        }
    }

    /// The view as the cursor lands in the grid the page shows: on the piano roll on the pattern's first note, else on
    /// the first step.
    pub fn landed(&self) -> PatternView {
        let first_note = note_steps(self.pattern()).first().copied();
        let step = first_note.filter(|_| self.shown() == PatternShown::PianoRoll);
        let mut view = self.view.clone();
        view.go_to_step(step.unwrap_or_default());
        view.go_to_pitch(None);
        view
    }
}
