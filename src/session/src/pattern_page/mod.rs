// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page as every front end shows it: what it holds while open (the view shown, its cursors, the steps on
//! screen and its sections open), and its drawing in each view, the steps, the piano roll and a kit's grid.

pub mod constants;
pub mod cursor;
mod describing;
mod drawing;
mod header;
pub mod kit;
pub mod moves;
pub mod roll;
pub mod roll_edits;
pub mod rows;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::{Pattern, TIME_SIGNATURE};
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};

use self::constants::{DIATONIC_NOTES, OPEN_AT_START};
use self::cursor::{RollCursor, RowsCursor};
use self::kit::KitCursor;
use self::roll::Roll;
use self::rows::{RowName, RowsViewInputs};
use crate::document::Document;
use crate::drawing::geometry::Size;
use crate::drawing::map::PageImage;
use crate::drawing::open_headings::OpenHeadings;
use crate::drawing::LABEL_GAP;
use crate::music::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, slot_name, slot_rows,
};
use crate::music::patterns::pattern_scale;

/// A line of a pattern's steps as a window draws them: a line above the first section's heading, counted from the top,
/// or a line of a section, by its title, counted from the first under its heading.
#[derive(Clone, Copy)]
pub enum StepsLine<'a> {
    Above(usize),
    Section(&'a str, usize),
}

/// What a pattern's page holds while it is open: the step under the cursor and the first step on screen, each view's
/// cursor, the sections of the steps that are open, and which of its views a melodic pattern shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternView {
    step: usize,
    first_step: usize,
    rows: RowsCursor,
    roll: RollCursor,
    kit: KitCursor,
    open: OpenHeadings,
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
            step: 0,
            first_step: 0,
            rows: RowsCursor { gauge_rows: DIATONIC_NOTES, ..RowsCursor::default() },
            roll: RollCursor::default(),
            kit: KitCursor::default(),
            open: OpenHeadings::of(&OPEN_AT_START),
            melodic: MelodicView::PianoRoll,
        }
    }
}

impl PatternView {
    /// The view as another pattern's page opens after this one: the same view and sections open, its cursors at the
    /// start.
    pub fn reopened(&self) -> PatternView {
        PatternView { open: self.open.clone(), melodic: self.melodic, ..PatternView::default() }
    }

    /// The step under the cursor, counted from 0.
    pub fn step(&self) -> usize {
        self.step
    }

    /// Put the cursor on a step.
    pub fn go_to_step(&mut self, step: usize) {
        self.step = step;
    }

    /// The row of the steps the cursor is on, counted from the first that can be reached.
    pub fn row(&self) -> usize {
        self.rows.row
    }

    /// Put the steps' cursor on a row.
    pub fn go_to_row(&mut self, row: usize) {
        self.rows.row = row;
    }

    /// Put the steps' cursor on their first row, scrolled to the top.
    pub fn go_to_top(&mut self) {
        self.rows.row = 0;
        self.rows.first_row = 0;
    }

    /// Put the piano roll's cursor on a pitch; none puts it on the pattern's first note again.
    pub fn go_to_pitch(&mut self, pitch: Option<i64>) {
        self.roll.pitch = pitch;
    }

    /// Open a section of the steps by its word, or close it where it is open.
    pub fn open_or_close(&mut self, section: &str) {
        self.open.toggle(section);
    }

    /// A kit's grid's cursor.
    pub fn kit(&self) -> &KitCursor {
        &self.kit
    }

    /// A kit's grid's cursor, to move.
    pub fn kit_mut(&mut self) -> &mut KitCursor {
        &mut self.kit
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

    /// What Tab does on a pattern's page: on a kit's grid, move between its voices and its lanes; else show the other
    /// view.
    pub fn show_next(&mut self, document: &Document, name: &str) {
        if self.shown(document, name) == PatternShown::KitGrid {
            self.kit.switch_part();
            return;
        }
        self.melodic = match self.melodic {
            MelodicView::PianoRoll => MelodicView::Steps,
            MelodicView::Steps => MelodicView::PianoRoll,
        };
    }
}

/// A pattern's page read from the set: the pattern by name, the track it was opened from where it was, and its view.
#[derive(Clone, Copy)]
pub struct PatternPage<'a> {
    pub document: &'a Document,
    pub name: &'a str,
    pub opened_track: Option<&'a str>,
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

    pub fn shown(&self) -> PatternShown {
        self.view.shown(self.document, self.name)
    }

    /// The rows of the steps view, read from the pattern.
    pub fn rows(&self) -> RowsViewInputs<'a> {
        let setlist = self.document.setlist();
        let song = self.document.song();
        let pattern = self.pattern();
        let (keyswitch_slots, keyswitch_hint) =
            slot_rows(self.document, self.name, self.opened_track);
        let (instrument, _) = keyswitch_instrument(self.document, self.name, self.opened_track);
        let keyswitches = instrument_keyswitches(self.document, instrument.as_deref());
        let slot_names = (0..keyswitches.len()).map(|slot| slot_name(&keyswitches, slot)).collect();
        RowsViewInputs {
            setlist,
            song,
            pattern,
            name: self.name.to_string(),
            scale: pattern_scale(setlist, song, self.name),
            open: &self.view.open,
            gauge_rows: self.view.rows.gauge_rows,
            default_octave: setlist.pattern_default_octave(pattern),
            keyswitch_slots,
            slot_names,
            keyswitch_hint,
        }
    }

    /// Whether a step can be taken out where the steps' cursor is: never the last step, nor on a drum's notes, whose
    /// letters take the key.
    pub fn can_remove_step(&self) -> bool {
        let rows = self.rows();
        let (_, cursor) = self.view.row_cursor(&rows);
        let takes_letters = rows.is_drum() && cursor == RowName::Row(PatternRowWords::DEGREE);
        self.step_count() > 1 && !takes_letters
    }

    pub fn label_width(&self, roll: &Roll<'_>) -> usize {
        let rows_width = self.rows().widest_label();
        if roll.pattern.is_drum() {
            return rows_width;
        }
        rows_width.max(roll.widest_row_label() + LABEL_GAP)
    }

    pub fn beats(&self, pattern: &Pattern) -> Vec<usize> {
        let signature = pattern
            .own(&TIME_SIGNATURE)
            .unwrap_or_else(|| self.document.song().get(&TIME_SIGNATURE));
        let step_size = self.document.setlist().pattern_step_size(pattern);
        (0..pattern.step_count() as usize)
            .filter(|step| signature.starts_a_beat(step_size * Rational::whole(*step as i128)))
            .collect()
    }

    /// The page drawn in the view it shows, in a body of a size, the step sounding where one is.
    pub fn drawn(&self, body: Size, sounding: Option<usize>) -> PageImage {
        match self.shown() {
            PatternShown::Steps => self.rows_body(body, sounding),
            PatternShown::PianoRoll => self.roll_body(body, sounding),
            PatternShown::KitGrid => self.kit_body(self.pattern(), body, sounding),
        }
    }
}
