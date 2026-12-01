// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's rows view: the pinned Degree gauge and Octave rows, then the rows in sections that open and
//! close, each row's cells per step, and the keys of the row the cursor is on.
//!
//! The step grid widget draws the rows view's grid; the rows view says what its parts hold.

mod drawing;
mod edits;
mod fitting;
mod keys;
mod statements;

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::file_format::{
    Row, TrackSetting, CC_ROWS, DRAW_NAMES, DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS,
    STATEMENT_ROWS,
};
use llamatron_model::schema::tables::limits::MIN_DEGREE;
use llamatron_model::schema::tables::rows::{RowDescription, ROW_DESCRIPTIONS};
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::file_format::{LfoSetting, StepStatement};
use llamatron_names::{file_format, generator_names, page_names};
use llamatron_strings::reprs;

pub use self::drawing::GridView;
pub use self::edits::{RowAsking, RowEdit};
pub use self::keys::RowKey;
pub use self::statements::{StatementAsking, StatementChange};
use crate::music::keyswitches::{slot_of_row, SLOT_ROWS};
use crate::music::patterns::{self, value};
use crate::widgets::panels::tree_view::OpenHeadings;

/// The sections open when the tracker starts.
pub const OPEN_AT_START: [&str; 2] = [page_names::BASICS, generator_names::TIMING];
const SECTIONS: [&str; 10] = [
    page_names::BASICS,
    page_names::CHORD_SECTION,
    generator_names::TIMING,
    page_names::KEYSWITCH_SECTION,
    page_names::ADVANCED,
    TrackSetting::CC,
    page_names::DRAW_APPLY,
    page_names::STOP_WHEN,
    page_names::RESTART_WHEN,
    page_names::MUTE_WHEN,
];

const GAUGE_ROWS_WITHOUT_SCALE: usize = 7;
const GAUGE_MIN_ROWS: usize = 3;
const LINES_AROUND_GRID: usize = 6;

/// The rows pinned at the top, Degree and Octave, which never scroll; the status line and the rule over the legend,
/// which the rows' room leaves out; the most text a cell shows; the digit keys a
/// degree is typed with; and what a row takes where its description says nothing: its highest octave, its longest gate
/// in whole notes, a step size of a sixteenth, and MIDI's top.
const PINNED_ROWS: usize = 2;
const STATUS_AND_RULE: usize = 2;
const CELL_TEXT_WIDTH: usize = 5;
const DIGIT_KEYS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
const DEFAULT_STEP_DIVISOR: i128 = 16;

/// A row of the rows view: a pattern row by its name, or a section's heading.
#[derive(Clone, Debug, PartialEq)]
pub enum RowName {
    Row(&'static str),
    Section(&'static str),
}

/// What the rows view reads of the pattern, gathered once a key or a drawing.
pub struct Rows<'a> {
    pub setlist: &'a Setlist,
    pub song: &'a Song,
    pub pattern: &'a Pattern,
    pub name: String,
    pub scale: Option<String>,
    pub open: &'a OpenHeadings,
    pub gauge_rows: usize,
    pub default_octave: i64,
    /// The slots the Keyswitch section has a row for, each slot's name, and the hint over them.
    pub keyswitch_slots: Vec<usize>,
    pub slot_names: Vec<String>,
    pub keyswitch_hint: String,
}

/// A row's description from the schema's table of rows, which describes every row the rows view shows.
#[expect(
    clippy::expect_used,
    reason = "the rows view's sections hold only rows the schema describes, every one reached by the key tour's sweep"
)]
fn described(row: &str) -> &'static RowDescription {
    // A keyswitch slot's row reads and writes the one Keyswitch row, and is described by it.
    let row = if slot_of_row(row).is_some() {
        Row::KEYSWITCH
    } else {
        row
    };
    ROW_DESCRIPTIONS
        .iter()
        .find(|found| found.name == row)
        .expect("every row is described")
}

fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => if *flag { "True" } else { "False" }.to_string(),
        _ => String::new(),
    }
}

fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        Data::Bool(flag) => if *flag { "True" } else { "False" }.to_string(),
        Data::List(items) => format!(
            "[{}]",
            items
                .iter()
                .map(data_text)
                .collect::<Vec<_>>()
                .join(reprs::REPR_ITEMS_JOIN)
        ),
        _ => String::new(),
    }
}

fn section_rows_of(section: &str) -> Vec<&'static str> {
    let draw_rows = || {
        DRAW_NOTE_ROWS
            .iter()
            .chain(DRAW_VELOCITY_ROWS)
            .chain(DRAW_RESET_ROWS)
            .map(|(_, row)| *row)
            .collect()
    };
    let statements = |kind: &str| {
        STATEMENT_ROWS
            .iter()
            .find(|(found, _)| *found == kind)
            .map_or(Vec::new(), |(_, rows)| rows.to_vec())
    };
    match section {
        page_names::BASICS => vec![Row::ACCIDENTAL, Row::VELOCITY, Row::ACCENT],
        page_names::CHORD_SECTION => vec![
            Row::CHORD,
            Row::TENSION,
            Row::CHORD_SCALE,
            Row::INVERSION,
            Row::DOUBLE,
            Row::OMIT,
            Row::BASS,
            Row::BASS_OCTAVE,
        ],
        generator_names::TIMING => vec![Row::TIE, Row::GATE, Row::DOT, Row::GLIDE],
        page_names::KEYSWITCH_SECTION => vec![Row::KEYSWITCH],
        page_names::ADVANCED => vec![
            Row::PROBABILITY,
            Row::RATCHET,
            Row::RATCHET_OFFSET,
            Row::GRAB,
        ],
        TrackSetting::CC => {
            let mut rows = CC_ROWS.to_vec();
            rows.push(Row::SLIDE);
            rows
        }
        page_names::DRAW_APPLY => draw_rows(),
        page_names::STOP_WHEN => statements(StepStatement::STOP),
        page_names::RESTART_WHEN => statements(LfoSetting::RESTART),
        _ => statements(TrackSetting::MUTE),
    }
}

impl<'a> Rows<'a> {
    fn is_drum(&self) -> bool {
        self.pattern.is_drum()
    }

    fn scale_size(&self) -> Option<usize> {
        self.scale
            .as_ref()
            .map(|scale| patterns::scale_half_steps(self.setlist, scale).len())
    }

    /// A section's rows, leaving out those a drum pattern has no use for.
    pub fn section_rows(&self, section: &str) -> Vec<&'static str> {
        if section == page_names::KEYSWITCH_SECTION {
            if self.is_drum() && !described(Row::KEYSWITCH).in_drum_patterns {
                return Vec::new();
            }
            return self
                .keyswitch_slots
                .iter()
                .map(|slot| SLOT_ROWS[*slot])
                .collect();
        }
        let mut names = section_rows_of(section);
        if section == page_names::DRAW_APPLY {
            let filled: Vec<&str> = DRAW_NAMES
                .iter()
                .filter(|draw| {
                    self.song.draws().iter().any(|(name, held)| {
                        name == *draw
                            && held
                                .get_written(file_format::DrawSetting::SLOTS)
                                .and_then(Data::as_list)
                                .is_some_and(|slots| slots.iter().any(|slot| !slot.is_null()))
                    })
                })
                .copied()
                .collect();
            names = [DRAW_NOTE_ROWS, DRAW_VELOCITY_ROWS, DRAW_RESET_ROWS]
                .iter()
                .flat_map(|by_draw| {
                    filled.iter().filter_map(|draw| {
                        by_draw
                            .iter()
                            .find(|(name, _)| name == draw)
                            .map(|(_, row)| *row)
                    })
                })
                .collect();
        }
        if self.is_drum() {
            names.retain(|row| described(row).in_drum_patterns);
        }
        names
    }

    pub fn shown_sections(&self) -> Vec<&'static str> {
        SECTIONS
            .iter()
            .filter(|section| !self.section_rows(section).is_empty())
            .copied()
            .collect()
    }

    fn is_open(&self, section: &str) -> bool {
        self.open.is_open(section)
    }

    /// The rows the cursor can reach: the pinned ones, then each section's heading with its rows when it's open.
    pub fn reachable(&self) -> Vec<RowName> {
        let mut names = vec![RowName::Row(Row::DEGREE), RowName::Row(Row::OCTAVE)];
        for section in self.shown_sections() {
            names.push(RowName::Section(section));
            if self.is_open(section) {
                names.extend(self.section_rows(section).into_iter().map(RowName::Row));
            }
        }
        names
    }

    /// Every row there could be, open or closed, which sizes the label column.
    pub fn every_row(&self) -> Vec<RowName> {
        let mut names = vec![RowName::Row(Row::DEGREE), RowName::Row(Row::OCTAVE)];
        for section in self.shown_sections() {
            names.push(RowName::Section(section));
            names.extend(self.section_rows(section).into_iter().map(RowName::Row));
        }
        names
    }

    pub fn section_of(&self, row: &RowName) -> Option<&'static str> {
        match row {
            RowName::Section(section) => Some(section),
            RowName::Row(name) => SECTIONS
                .iter()
                .find(|section| section_rows_of(section).contains(name))
                .copied(),
        }
    }

    // The Degree gauge.
    fn has_gauge(&self) -> bool {
        !self.is_drum()
    }

    pub fn full_rows(&self) -> usize {
        self.scale_size().unwrap_or(GAUGE_ROWS_WITHOUT_SCALE)
    }

    fn rows_shown(&self) -> usize {
        self.full_rows().min(self.gauge_rows.max(GAUGE_MIN_ROWS))
    }

    fn shown_degree(&self, step: usize) -> Option<i64> {
        let degree = value(self.pattern, Row::DEGREE, step)?.as_i64()?;
        match self.scale_size() {
            Some(size) if self.has_gauge() => {
                Some((degree - MIN_DEGREE).rem_euclid(size as i64) + MIN_DEGREE)
            }
            _ => Some(degree),
        }
    }

    fn octave_shift(&self, step: usize) -> i64 {
        let Some(degree) = value(self.pattern, Row::DEGREE, step).and_then(Data::as_whole) else {
            return 0;
        };
        match self.scale_size() {
            Some(size) if self.has_gauge() => (degree as i64 - MIN_DEGREE).div_euclid(size as i64),
            _ => 0,
        }
    }

    fn degree_limit(&self) -> usize {
        self.scale_size()
            .unwrap_or_else(|| patterns::degree_limit(self.setlist, self.song, &self.name))
    }

    pub fn height(&self, row: &RowName) -> usize {
        self.labels(row).len()
    }

    pub fn rule_before(&self, row: &RowName) -> bool {
        matches!(row, RowName::Section(_))
    }

    pub fn rule_after(&self, row: &RowName) -> bool {
        match row {
            RowName::Section(_) => true,
            RowName::Row(name) => {
                *name == Row::OCTAVE || (*name == Row::DEGREE && self.has_gauge())
            }
        }
    }

    pub fn marks_label(&self, row: &RowName) -> bool {
        matches!(row, RowName::Section(_))
    }

    /// Whether a step plays its note with a keyswitch slot's keyswitch.
    fn slot_is_on(&self, slot: usize, step: usize) -> bool {
        value(self.pattern, Row::KEYSWITCH, step)
            .and_then(Data::as_list)
            .is_some_and(|slots| {
                slots
                    .iter()
                    .any(|each| each.as_whole() == Some(slot as i128))
            })
    }

    fn on_rests(&self, name: &str) -> bool {
        name == Row::DEGREE
            || name == Row::TIE
            || name == Row::GRAB
            || name == Row::SLIDE
            || CC_ROWS.contains(&name)
            || DRAW_NOTE_ROWS
                .iter()
                .chain(DRAW_VELOCITY_ROWS)
                .chain(DRAW_RESET_ROWS)
                .any(|(_, row)| *row == name)
            || STATEMENT_ROWS.iter().any(|(_, rows)| rows.contains(&name))
    }

    fn is_note(&self, step: usize) -> bool {
        patterns::has_sound(self.pattern, step)
    }

    fn statement_place(name: &str) -> Option<(&'static str, usize)> {
        STATEMENT_ROWS.iter().find_map(|(kind, rows)| {
            rows.iter()
                .position(|row| *row == name)
                .map(|place| (*kind, place))
        })
    }

    /// A step's statement of a kind: its parts, None for a part left out, or None where it names no register.
    fn statement(&self, kind: &str, step: usize) -> Option<Vec<Option<&'a Data>>> {
        let rows = STATEMENT_ROWS.iter().find(|(found, _)| *found == kind)?.1;
        let parts: Vec<Option<&Data>> = rows
            .iter()
            .map(|row| value(self.pattern, row, step))
            .collect();
        parts[0]?;
        Some(parts)
    }

    pub fn blocked(&self, row: &RowName, step: usize) -> bool {
        let RowName::Row(name) = row else {
            return false;
        };
        if *name == Row::TIE {
            return self.is_note(step);
        }
        if *name == Row::TENSION || *name == Row::INVERSION || *name == Row::CHORD_SCALE {
            let chorded =
                *name == Row::CHORD_SCALE || value(self.pattern, Row::CHORD, step).is_some();
            return !self.is_note(step) || !chorded;
        }
        if let Some((kind, place)) = Self::statement_place(name) {
            if kind == LfoSetting::RESTART && step == 0 {
                return true;
            }
            if place == 0 {
                return false;
            }
            return self
                .statement(kind, step)
                .is_none_or(|parts| parts[place].is_none());
        }
        !(self.is_note(step) || self.on_rests(name))
    }
}

/// The note a grab on an empty step of a drum pattern plays.
const DRUM_GRAB_NOTE: &str = "C";

#[cfg(test)]
mod tests;
