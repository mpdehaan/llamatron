// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page as every front end holds it while it is open: the view shown, its cursors and its sections open,
//! read with the pattern from the set.

pub mod kit;
pub mod moves;
pub mod questions;
pub mod roll_edits;
pub mod rows;

use std::collections::BTreeSet;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::pages::pattern_cursor::{KitCursorRow, PatternCursor};
use llamatron_model::pages::pattern_rows::{PatternRows, RowName};
use llamatron_model::pages::row_sections::RowSection;

/// The velocity of the first hit that a person puts in a kit's grid.
const STARTING_VELOCITY: i64 = 100;

/// The sections of the steps open as the program starts.
const OPEN_AT_START: [RowSection; 2] = [RowSection::Basics, RowSection::Timing];

/// What a pattern's page holds while it is open: its cursor, the velocity the next hit a person puts in a kit's grid
/// starts at, the sections of the steps that are open, and which of its views a melodic pattern shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternView {
    cursor: PatternCursor,
    velocity: i64,
    open: BTreeSet<RowSection>,
    melodic: MelodicView,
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
            velocity: STARTING_VELOCITY,
            open: BTreeSet::from(OPEN_AT_START),
            melodic: MelodicView::PianoRoll,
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

    /// Put the cursor on a place of the page.
    pub fn go_to(&mut self, cursor: PatternCursor) {
        self.cursor = cursor;
    }

    /// Put a kit's cursor on a row of its grid.
    pub fn go_to_kit_row(&mut self, kit: KitCursorRow) {
        self.cursor.kit = kit;
    }

    /// Keep a velocity stepped to for the next hit put in.
    pub fn keep_velocity(&mut self, velocity: i64) {
        self.velocity = velocity;
    }

    /// The sections of the steps open.
    pub fn open_sections(&self) -> &BTreeSet<RowSection> {
        &self.open
    }

    /// Put the cursor on a step.
    pub fn go_to_step(&mut self, step: usize) {
        self.cursor.step = step;
    }

    /// Put the steps' cursor on a row.
    pub fn go_to_row(&mut self, row: usize) {
        self.cursor.row = row;
    }

    /// Put the steps' cursor on their first row.
    pub fn go_to_top(&mut self) {
        self.cursor.row = 0;
    }

    /// Put the piano roll's cursor on a pitch; none puts it on the pattern's first note again.
    pub fn go_to_pitch(&mut self, pitch: Option<i64>) {
        self.cursor.pitch = pitch;
    }

    /// Open a section of the steps, or close it where it is open.
    pub fn open_or_close(&mut self, section: RowSection) {
        if !self.open.remove(&section) {
            self.open.insert(section);
        }
    }

    /// The view a pattern's page shows.
    pub fn shown(&self, document: &Document, name: &str) -> PatternShown {
        let pattern = document.setlist().pattern(name);
        match pattern.map(|pattern| pattern.get(&TRACK_TYPE)) {
            Some(TrackType::Kit) => PatternShown::KitGrid,
            Some(TrackType::Normal) if self.melodic == MelodicView::PianoRoll => {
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

/// A pattern's page read from the set: the pattern by name, and its view.
#[derive(Clone, Copy)]
pub struct PatternPage<'a> {
    pub document: &'a Document,
    pub name: &'a str,
    pub view: &'a PatternView,
}

impl<'a> PatternPage<'a> {
    /// The pattern, which the page closes on when it is gone and follows through renames.
    #[expect(
        clippy::expect_used,
        reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
    )]
    pub fn pattern(&self) -> &'a Pattern {
        self.document.setlist().pattern(self.name).expect("the page's pattern is in the set")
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

    /// Whether a step can be taken out where the steps' cursor is: never the last step, nor on a drum's notes, whose
    /// letters take the key.
    pub fn can_remove_step(&self) -> bool {
        let rows = self.rows();
        let (_, cursor) = rows.reachable_row(self.view.row());
        let takes_letters = rows.is_drum() && cursor == RowName::Row(PatternRowWords::DEGREE);
        self.step_count() > 1 && !takes_letters
    }
}
