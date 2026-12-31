// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's grid asks of the pattern it draws: its rows, named by numbers that fall from the highest row to the
//! lowest, and the notes on them. What a kind of pattern leaves out, it does not have.

use std::ops::Range;

use llamatron_math::Rational;
use llamatron_model::objects::pattern::note_settings::NoteSettings;
use llamatron_model::objects::pattern::roll_notes::RollNote;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::pattern_cursor::PatternCursor;

use crate::clip_picture::PictureNotes;
use crate::pattern::chord_row::LabeledChord;
use crate::pattern::room::CellSize;
use crate::pattern_grid::CellKind;
use crate::roll_grid::{NoteEdges, RollGlide};

/// The fewest rows the box under the grid leaves it: the cursor's.
pub(super) const LEAST_ROWS: usize = 1;

pub(super) trait NoteRows {
    fn pattern(&self) -> &Pattern;

    /// The sizes its cells can have, largest first.
    fn cell_sizes(&self) -> &'static [CellSize];

    fn rows(&self) -> Vec<i64>;

    /// How many rows, with the box under them, a size of the cells must have room for to be taken before a smaller one.
    fn rows_to_fit(&self) -> usize;

    fn row_label(&self, row: i64) -> String;

    /// The row of a cursor, or the nearest to it among the rows there are.
    fn cursor_row(&self, cursor: &PatternCursor, rows: &[i64]) -> i64;

    /// A cursor put on the nearest row to it.
    fn placed_cursor(&self, cursor: PatternCursor, rows: &[i64]) -> PatternCursor;

    /// The lines the whole pattern drawn small takes: one for its notes, and one for the names of chords where rows of
    /// this kind can have them.
    fn overview_lines(&self) -> usize;

    /// The fewest rows on screen under the whole pattern drawn small.
    fn rows_under_overview(&self) -> usize;

    fn note_on(&self, row: i64, step: usize) -> Option<RollNote>;

    fn has_note(&self, row: i64) -> bool;

    fn note_settings(&self, note: &RollNote) -> NoteSettings;

    /// The notes of the whole pattern as they are drawn small.
    fn picture_notes(&self) -> PictureNotes;

    fn note_edges(&self) -> NoteEdges;

    fn note_kind(&self, _note: &RollNote) -> CellKind {
        CellKind::Note
    }

    fn note_mark(&self, _note: &RollNote) -> Option<String> {
        None
    }

    /// Whether a note's ratchet repeats in its first step alone.
    fn repeats_in_first_step(&self, _note: &RollNote) -> bool {
        false
    }

    /// Whether a row is drawn dimmer than the others, as one that its scale does not have.
    fn is_dim(&self, _row: i64) -> bool {
        false
    }

    /// The lowest row on screen when the grid opens; none where it opens around its cursor.
    fn opening_row(&self) -> Option<i64> {
        None
    }

    fn is_outside_drum_octave(&self, _row: i64) -> bool {
        false
    }

    fn starts_an_octave(&self, _row: i64) -> bool {
        false
    }

    /// Among some rows from the highest, those that an octave ends under, by their places, with the octave's name.
    fn octave_ends(&self, _rows: &[i64]) -> Vec<(usize, String)> {
        Vec::new()
    }

    /// The chords that sound under the pattern.
    fn chords(&self) -> Vec<LabeledChord> {
        Vec::new()
    }

    /// The chords named over the whole pattern drawn small: of two on one step, the first is the one to name.
    fn overview_chords(&self) -> Vec<LabeledChord> {
        Vec::new()
    }

    /// The steps over which a row is a note of the chord under the pattern.
    fn chord_steps(&self, _row: i64) -> Vec<Range<usize>> {
        Vec::new()
    }

    /// The parts of a row, in steps, that the notes of a pattern compared are seen on.
    fn compared_on(&self, _row: i64) -> Vec<Range<Rational>> {
        Vec::new()
    }

    fn glides(&self) -> Vec<RollGlide> {
        Vec::new()
    }
}
