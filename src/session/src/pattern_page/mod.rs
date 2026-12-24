// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page as every front end holds it while it is open: the view shown, its cursors and its sections open,
//! read with the pattern from the set.

pub mod grids;
pub mod kit;
pub mod questions;
pub mod roll_behind;
pub mod roll_edits;
#[cfg(test)]
mod rows_tests;

use std::collections::BTreeSet;
use std::sync::Arc;

use llamatron_document::Document;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::pattern_cursor::{KitCursorRow, MovedView, PatternCursor};
use llamatron_model::pages::pattern_rows::{PatternRows, RowName};
use llamatron_model::pages::row_sections::RowSection;

use crate::pattern_page::roll_behind::RollBehind;

/// The velocity of the first hit that a person puts in a kit's grid.
const STARTING_VELOCITY: i64 = 100;

/// The sections of the steps open as the program starts.
const OPEN_AT_START: [RowSection; 2] = [RowSection::Basics, RowSection::Timing];

/// What a pattern's page stores while it is open: its cursor, the part of the pattern a person moved the view to, the
/// velocity the next hit a person puts in a kit's grid starts at, the kit's voice a hit was last put on, the sections of the steps that are open, which of its views a
/// melodic pattern shows, the pitches of the piano roll's rows as the button went down on it, until it is let go, so
/// that no row comes or goes under the pointer, none while it is not pressed; and what the roll shows behind its notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternView {
    cursor: PatternCursor,
    moved: MovedView,
    velocity: i64,
    put_voice: Option<usize>,
    open: BTreeSet<RowSection>,
    melodic: MelodicView,
    fixed_rows: Option<Vec<i64>>,
    behind: Arc<RollBehind>,
}

/// The view a melodic pattern shows: its piano roll, or its steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MelodicView {
    PianoRoll,
    Steps,
}

/// The view a pattern's page shows: a kit pattern's grid, else the melodic view chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternShown {
    Steps,
    PianoRoll,
    KitGrid,
}

impl Default for PatternView {
    fn default() -> PatternView {
        PatternView {
            cursor: PatternCursor::default(),
            moved: MovedView::default(),
            velocity: STARTING_VELOCITY,
            put_voice: None,
            open: BTreeSet::from(OPEN_AT_START),
            melodic: MelodicView::PianoRoll,
            fixed_rows: None,
            behind: Arc::default(),
        }
    }
}

impl PatternView {
    /// Where the page has its cursor.
    pub fn cursor(&self) -> PatternCursor {
        self.cursor
    }

    /// The step under the cursor, counted from 0.
    pub fn step(&self) -> usize {
        self.cursor.step
    }

    /// The steps' row under the cursor, by its place among the rows reachable.
    pub fn row(&self) -> usize {
        self.cursor.row
    }

    /// The piano roll's pitch under the cursor; none for the pattern's first note.
    pub fn pitch(&self) -> Option<i64> {
        self.cursor.pitch
    }

    /// The row of a kit's grid under the cursor.
    pub fn kit(&self) -> KitCursorRow {
        self.cursor.kit
    }

    /// The velocity a hit a person puts in starts at: the last one stepped to.
    pub fn velocity(&self) -> i64 {
        self.velocity
    }

    /// Put the cursor on a place of the page; where that moves it, the view shows the cursor again.
    pub fn go_to(&mut self, cursor: PatternCursor) {
        if cursor != self.cursor {
            self.cursor = cursor;
            self.show_cursor();
        }
    }

    /// Move the view back to the cursor, wherever a person moved it.
    pub fn show_cursor(&mut self) {
        self.moved = MovedView::default();
    }

    /// The part of the pattern a person moved the view to.
    pub fn moved(&self) -> MovedView {
        self.moved
    }

    /// Move the piano roll's view so that its highest row on screen is a pitch's, the cursor staying.
    pub fn show_from_pitch(&mut self, pitch: i64) {
        self.moved.top_pitch = Some(pitch);
    }

    /// Move the kit's view so that the first of its voices on screen is on a line from their top, the cursor staying.
    fn show_from_voice_line(&mut self, line: usize) {
        self.moved.top_voice_line = Some(line);
    }

    /// Move the view of the steps so that the first on screen is a step, the cursor staying.
    pub fn show_from_step(&mut self, step: usize) {
        self.moved.first_step = Some(step);
    }

    /// What the piano roll shows behind its notes, and where it is from.
    pub fn behind(&self) -> &RollBehind {
        &self.behind
    }

    /// Put what the piano roll shows behind its notes there, worked out for the set as it is now.
    pub(crate) fn put_behind(&mut self, behind: Arc<RollBehind>) {
        self.behind = behind;
    }

    /// Keep a velocity stepped to for the next hit put in.
    pub fn keep_velocity(&mut self, velocity: i64) {
        self.velocity = velocity;
    }

    /// The kit's voice whose hits its lanes show: the cursor's on a lane; else the voice a hit was last put on, or the
    /// cursor's before any was (2562).
    pub fn lanes_voice(&self) -> usize {
        match self.cursor.kit {
            KitCursorRow::Lane { voice, .. } => voice,
            KitCursorRow::Voice(voice) => self.put_voice.unwrap_or(voice),
        }
    }

    /// Note that a hit was put on the kit's voice under the cursor, whose hits the lanes then show.
    pub fn note_put_voice(&mut self) {
        if let KitCursorRow::Voice(voice) = self.cursor.kit {
            self.put_voice = Some(voice);
        }
    }

    /// The sections of the steps open.
    pub fn open_sections(&self) -> &BTreeSet<RowSection> {
        &self.open
    }

    /// Put the cursor on a step.
    pub fn go_to_step(&mut self, step: usize) {
        self.go_to(PatternCursor { step, ..self.cursor });
    }

    /// Put the steps' cursor on their first row.
    pub fn go_to_top(&mut self) {
        self.go_to(PatternCursor { row: 0, ..self.cursor });
    }

    /// Put the piano roll's cursor on a pitch; none puts it on the pattern's first note again.
    pub fn go_to_pitch(&mut self, pitch: Option<i64>) {
        self.go_to(PatternCursor { pitch, ..self.cursor });
    }

    /// The pitches of the piano roll's rows while the button is down on it; none while it is not.
    pub fn fixed_rows(&self) -> Option<&[i64]> {
        self.fixed_rows.as_deref()
    }

    /// Fix the piano roll's rows, as the button goes down on it.
    fn fix_rows(&mut self, rows: Vec<i64>) {
        self.fixed_rows = Some(rows);
    }

    /// Let the piano roll's rows follow the pattern's notes again, as the button is let go.
    pub(crate) fn free_rows(&mut self) {
        self.fixed_rows = None;
    }

    /// Open a section of the steps, or close it where it is open.
    fn open_or_close(&mut self, section: RowSection) {
        if !self.open.remove(&section) {
            self.open.insert(section);
        }
    }

    /// The view a pattern's page shows: a kit's grid on a kit's pattern, else the piano roll or the steps, as chosen.
    pub fn shown(&self, document: &Document, name: &str) -> PatternShown {
        match document.setlist().pattern_type(name) {
            Some(TrackType::Kit) => PatternShown::KitGrid,
            Some(TrackType::Normal | TrackType::Drum) if self.melodic == MelodicView::PianoRoll => {
                PatternShown::PianoRoll
            }
            _ => PatternShown::Steps,
        }
    }

    /// The view showing a melodic pattern's piano roll or its steps, as a front end with a tab for each chooses.
    pub fn showing(&self, melodic: MelodicView) -> PatternView {
        PatternView { melodic, ..self.clone() }
    }
}

/// A pattern's page read from the set: the pattern by name, its view, and the track whose clip opened it, where one did.
#[derive(Clone, Copy)]
pub struct PatternPage<'a> {
    pub document: &'a Document,
    pub name: &'a str,
    pub view: &'a PatternView,
    pub opened_track: Option<TrackId>,
}

impl<'a> PatternPage<'a> {
    /// The view once a section of the steps is opened, or closed where it is open, with the cursor's row at the
    /// section's heading, so that the next key acts there and never on the row the cursor was on before.
    pub fn with_section_switched(&self, section: RowSection) -> PatternView {
        let mut view = self.view.clone();
        view.open_or_close(section);
        let rows = PatternPage { view: &view, ..*self }.rows().reachable_rows();
        let is_heading = |row: &RowName| *row == RowName::Section(section.word());
        if let Some(heading) = rows.iter().position(is_heading) {
            view.cursor.row = heading;
        }
        view
    }

    /// The pattern; none where the set no longer has it, before the page closes on it.
    pub fn pattern(&self) -> Option<&'a Pattern> {
        self.document.setlist().pattern(self.name)
    }

    pub fn step_count(&self) -> usize {
        self.document
            .setlist()
            .pattern(self.name)
            .map_or(1, |pattern| pattern.step_count() as usize)
    }

    /// The cursor's step, held to the pattern's last.
    pub fn cursor_step(&self) -> usize {
        self.view.step().min(self.step_count().saturating_sub(1))
    }

    pub fn shown(&self) -> PatternShown {
        self.view.shown(self.document, self.name)
    }

    /// The rows of the steps view, read from the pattern.
    #[expect(
        clippy::expect_used,
        reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
    )]
    pub fn rows(&self) -> PatternRows<'a> {
        PatternRows::new(self.document.scope(), (self.name, None), &self.view.open)
            .expect("the page's pattern is in the set")
    }

    /// Whether a step can be taken out: never the last.
    pub fn can_remove_step(&self) -> bool {
        self.step_count() > 1
    }

    /// Whether the steps' cursor is on a drum's notes, which a note's letter writes.
    pub fn is_on_drum_notes(&self) -> bool {
        let rows = self.rows();
        let (_, cursor) = rows.reachable_row(self.view.row());
        rows.is_drum() && cursor == RowName::Row(PatternRowWords::DEGREE)
    }
}
