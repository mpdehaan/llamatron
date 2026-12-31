// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll's rows, a row a pitch, as a pattern's grid draws them.

use std::ops::Range;

use llamatron_math::Rational;
use llamatron_model::objects::pattern::chord_spans::SoundingChord;
use llamatron_model::objects::pattern::note_settings::NoteSettings;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::pattern_cursor::PatternCursor;
use llamatron_strings::marks;

use crate::clip_picture::PictureNotes;
use crate::drawn::LineKind;
use crate::pattern::chord_row::LabeledChord;
use crate::pattern::note_rows::{NoteRows, LEAST_ROWS};
use crate::pattern::room::{CellSize, ROLL_CELLS};
use crate::pattern_grid::CellKind;
use crate::roll_grid::{NoteEdges, RollGlide};

/// The cells of a roll while the box under it does not fit whole at the usual size, as wide and not as high.
const LOW_CELLS: CellSize = CellSize { width: ROLL_CELLS.width, line_kind: LineKind::Text };
const OVERVIEW_LINES: usize = 2;
/// An octave of most scales and a few rows more, so that a small window gives its height to the notes.
const ROWS_UNDER_OVERVIEW: usize = 10;

/// A chord as the scale of a roll's rows spells it.
fn labeled_chord(roll: &Roll<'_>, chord: &SoundingChord) -> LabeledChord {
    LabeledChord {
        sounding: chord.clone(),
        name: roll.chord_name(chord),
        root: roll.chord_root_name(chord),
        notes: roll.chord_note_names(chord),
    }
}

impl NoteRows for Roll<'_> {
    fn pattern(&self) -> &Pattern {
        self.pattern
    }

    fn cell_sizes(&self) -> &'static [CellSize] {
        &[ROLL_CELLS, LOW_CELLS]
    }

    fn rows(&self) -> Vec<i64> {
        Roll::rows(self)
    }

    fn rows_to_fit(&self) -> usize {
        LEAST_ROWS
    }

    fn row_label(&self, row: i64) -> String {
        Roll::row_label(self, row)
    }

    fn cursor_row(&self, cursor: &PatternCursor, rows: &[i64]) -> i64 {
        self.cursor_pitch(cursor.pitch, rows)
    }

    fn placed_cursor(&self, cursor: PatternCursor, rows: &[i64]) -> PatternCursor {
        PatternCursor { pitch: Some(self.cursor_row(&cursor, rows)), ..cursor }
    }

    fn overview_lines(&self) -> usize {
        OVERVIEW_LINES
    }

    fn rows_under_overview(&self) -> usize {
        ROWS_UNDER_OVERVIEW
    }

    fn note_on(&self, row: i64, step: usize) -> Option<RollNote> {
        Roll::note_on(self, row, step).copied()
    }

    fn has_note(&self, row: i64) -> bool {
        Roll::has_note(self, row)
    }

    fn note_settings(&self, note: &RollNote) -> NoteSettings {
        NoteSettings::from_step(self, note.first_step())
    }

    fn picture_notes(&self) -> PictureNotes {
        PictureNotes::of_roll(self)
    }

    fn note_edges(&self) -> NoteEdges {
        NoteEdges::Dragged
    }

    fn note_kind(&self, note: &RollNote) -> CellKind {
        let start = note.first_step();
        if self.pitch_of(start) != Some(note.pitch()) {
            CellKind::Ghost
        } else if self.is_root_moved_or_omitted(start) {
            CellKind::Hollow
        } else {
            CellKind::Note
        }
    }

    /// A grab's mark, else the note's accidental where the rows are degrees alone.
    fn note_mark(&self, note: &RollNote) -> Option<String> {
        let start = note.first_step();
        if self.grabs(start) {
            Some(marks::MSG_GRAB_NOTE_MARK.to_string())
        } else if self.is_accidental_marked() {
            self.accidental_symbol(start).map(str::to_string)
        } else {
            None
        }
    }

    fn repeats_in_first_step(&self, note: &RollNote) -> bool {
        self.is_long_by_ties(note.first_step())
    }

    fn is_dim(&self, row: i64) -> bool {
        !self.is_degree(row)
    }

    fn opening_row(&self) -> Option<i64> {
        self.drum_octave().map(|octave| octave.start)
    }

    fn is_outside_drum_octave(&self, row: i64) -> bool {
        self.drum_octave().is_some_and(|octave| !octave.contains(&row))
    }

    fn starts_an_octave(&self, row: i64) -> bool {
        Roll::starts_an_octave(self, row)
    }

    fn octave_ends(&self, rows: &[i64]) -> Vec<(usize, String)> {
        Roll::octave_ends(self, rows)
    }

    fn chords(&self) -> Vec<LabeledChord> {
        Roll::chords(self).iter().map(|chord| labeled_chord(self, chord)).collect()
    }

    fn overview_chords(&self) -> Vec<LabeledChord> {
        self.chords_with_own().iter().map(|chord| labeled_chord(self, chord)).collect()
    }

    fn chord_steps(&self, row: i64) -> Vec<Range<usize>> {
        Roll::chord_steps(self, row)
    }

    fn compared_on(&self, row: i64) -> Vec<Range<Rational>> {
        Roll::compared_on(self, row)
    }

    fn glides(&self) -> Vec<RollGlide> {
        Roll::glides(self).into_iter().map(|[from, to]| RollGlide { from, to }).collect()
    }
}
