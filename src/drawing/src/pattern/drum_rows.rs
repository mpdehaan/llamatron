// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's rows, a row a drum, as a pattern's grid draws them.

use llamatron_model::objects::pattern::kit_grid::KitGrid;
use llamatron_model::objects::pattern::kit_hits::PLAIN_HIT;
use llamatron_model::objects::pattern::note_settings::NoteSettings;
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::step_description::hit_description;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::song::Song;
use llamatron_model::pages::pattern_cursor::{KitCursorRow, PatternCursor};

use crate::clip_picture::PictureNotes;
use crate::drawn::LineKind;
use crate::pattern::note_rows::NoteRows;
use crate::pattern::room::{CellSize, ROLL_CELLS};
use crate::roll_grid::NoteEdges;

/// The cells of a kit whose drums do not all fit at the Roll's size.
const SMALL_CELLS: CellSize = CellSize { width: 3, line_kind: LineKind::Text };
const OVERVIEW_LINES: usize = 1;

impl NoteRows for KitGrid<'_> {
    fn pattern(&self) -> &Pattern {
        self.pattern
    }

    fn cell_sizes(&self) -> &'static [CellSize] {
        &[ROLL_CELLS, SMALL_CELLS]
    }

    fn rows(&self) -> Vec<i64> {
        KitGrid::rows(self)
    }

    fn row_label(&self, row: i64) -> String {
        self.drum(row).name.clone()
    }

    fn cursor_row(&self, cursor: &PatternCursor, _rows: &[i64]) -> i64 {
        self.nearest_row(cursor.kit.voice() as i64)
    }

    fn placed_cursor(&self, cursor: PatternCursor, rows: &[i64]) -> PatternCursor {
        let voice = self.cursor_row(&cursor, rows) as usize;
        let kit = match cursor.kit {
            KitCursorRow::Voice(_) => KitCursorRow::Voice(voice),
            KitCursorRow::Lane { lane, .. } => KitCursorRow::Lane { voice, lane },
        };
        PatternCursor { kit, ..cursor }
    }

    fn description(&self, _song: &Song, (row, step): (i64, usize)) -> String {
        let velocity = self.hit(row, step).map(|hit| hit.velocity);
        hit_description((&self.drum(row).name, velocity), step)
    }

    fn overview_lines(&self) -> usize {
        OVERVIEW_LINES
    }

    fn rows_under_overview(&self) -> usize {
        self.drums().len()
    }

    fn note_on(&self, row: i64, step: usize) -> Option<RollNote> {
        KitGrid::note_on(self, row, step)
    }

    fn has_note(&self, row: i64) -> bool {
        self.has_hit(row)
    }

    fn note_settings(&self, note: &RollNote) -> NoteSettings {
        let hit = self.hit(note.pitch(), note.first_step());
        NoteSettings::from_hit(hit.unwrap_or(PLAIN_HIT))
    }

    fn picture_notes(&self) -> PictureNotes {
        PictureNotes::of_kit(self.pattern, self.pattern.step_count() as usize)
    }

    fn note_edges(&self) -> NoteEdges {
        NoteEdges::Fixed
    }
}
