// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's steps view: which rows it has, and what they read from the pattern.

mod drawing;
pub mod edits;
mod fitting;
pub mod statements;
mod text;

use llamatron_core::data::Data;
use llamatron_drawing::open_headings::OpenHeadings;
use llamatron_model::constants::row_sections::{DRAW_APPLY, KEYSWITCH_SECTION};
use llamatron_model::file::constants::file_format::{
    PatternRowWords, StepStatement, TrackWords, CC_ROWS, DRAW_NAMES, DRAW_NOTE_ROWS,
    DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS, STATEMENT_ROWS,
};
use llamatron_model::objects::pattern::keyswitches::{slot_of_row, SLOT_ROWS};
use llamatron_model::objects::pattern::notes::{self, value};
use llamatron_model::objects::pattern::rows::{
    Plain, RowDescription, MIN_DEGREE, ROW_DESCRIPTIONS,
};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_strings::reprs;
use llamatron_synthesis::constants::file_format::LfoWords;

pub use self::drawing::RowsGridView;

const GAUGE_ROWS_WITHOUT_SCALE: usize = 7;
const GAUGE_MIN_ROWS: usize = 3;
const LINES_AROUND_GRID: usize = 6;

/// The rows above the sections, Degree and Octave, which never scroll.
pub const PINNED_ROWS: usize = 2;
const STATUS_AND_RULE: usize = 2;
pub const CELL_TEXT_WIDTH: usize = 5;

#[derive(Clone, Debug, PartialEq)]
pub enum RowName {
    Row(&'static str),
    Section(&'static str),
}

pub struct RowsViewInputs<'a> {
    pub(super) setlist: &'a Setlist,
    pub(super) song: &'a Song,
    pub(super) pattern: &'a Pattern,
    pub(super) name: String,
    pub(super) scale: Option<String>,
    pub(super) open: &'a OpenHeadings,
    pub(super) gauge_rows: usize,
    pub(super) default_octave: i64,
    pub(super) default_velocity: i64,
    pub(super) keyswitch_slots: Vec<usize>,
    pub(super) slot_names: Vec<String>,
    pub(super) keyswitch_hint: String,
}

#[expect(
    clippy::expect_used,
    reason = "the rows view's sections hold only rows the schema describes, every one reached by the key tour's sweep"
)]
pub fn described(row: &str) -> &'static RowDescription {
    let row = if slot_of_row(row).is_some() { PatternRowWords::KEYSWITCH } else { row };
    ROW_DESCRIPTIONS.iter().find(|found| found.name == row).expect("every row is described")
}

pub fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => if *flag { "True" } else { "False" }.to_string(),
        _ => String::new(),
    }
}

pub fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        Data::Bool(flag) => if *flag { "True" } else { "False" }.to_string(),
        Data::List(items) => format!(
            "[{}]",
            items.iter().map(data_text).collect::<Vec<_>>().join(reprs::REPR_ITEMS_JOIN)
        ),
        _ => String::new(),
    }
}

fn section_rows_of(section: &str) -> Vec<&'static str> {
    let Some(section) = RowSection::named(section) else {
        return Vec::new();
    };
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
        RowSection::Basics => {
            vec![PatternRowWords::ACCIDENTAL, PatternRowWords::VELOCITY, PatternRowWords::ACCENT]
        }
        RowSection::Chord => vec![
            PatternRowWords::CHORD,
            PatternRowWords::TENSION,
            PatternRowWords::CHORD_SCALE,
            PatternRowWords::INVERSION,
            PatternRowWords::DOUBLE,
            PatternRowWords::OMIT,
            PatternRowWords::BASS,
            PatternRowWords::BASS_OCTAVE,
        ],
        RowSection::Timing => vec![
            PatternRowWords::TIE,
            PatternRowWords::GATE,
            PatternRowWords::DOT,
            PatternRowWords::GLIDE,
        ],
        RowSection::Keyswitch => vec![PatternRowWords::KEYSWITCH],
        RowSection::Advanced => {
            vec![
                PatternRowWords::PROBABILITY,
                PatternRowWords::RATCHET,
                PatternRowWords::RATCHET_OFFSET,
                PatternRowWords::GRAB,
            ]
        }
        RowSection::Ccs => {
            let mut rows = CC_ROWS.to_vec();
            rows.push(PatternRowWords::SLIDE);
            rows
        }
        RowSection::UseDraws => draw_rows(),
        RowSection::StopWhen => statements(StepStatement::STOP),
        RowSection::RestartWhen => statements(LfoWords::RESTART),
        RowSection::MuteWhen => statements(TrackWords::MUTE),
    }
}

impl<'a> RowsViewInputs<'a> {
    pub fn setlist(&self) -> &'a Setlist {
        self.setlist
    }

    pub fn pattern(&self) -> &'a Pattern {
        self.pattern
    }

    /// The scale the pattern plays in where it has one.
    pub fn scale(&self) -> Option<&str> {
        self.scale.as_deref()
    }

    /// The octave a step without its own plays in.
    pub fn default_octave(&self) -> i64 {
        self.default_octave
    }

    /// The number a blank step of a number row plays at, which stepping or typing it starts from: the row's default; for
    /// the row whose blank plays its track's value, Velocity, the Default velocity of the track the page was opened
    /// from, else the song's; else 0.
    pub fn blank_number(&self, row: &str) -> i64 {
        let described = described(row);
        match described.default {
            Some(Plain::Whole(whole)) => whole,
            _ if described.inherited => self.default_velocity,
            _ => 0,
        }
    }

    /// Whether a step's cell on a row shows that it plays the value its track or song gives: a sounding step, or a rest
    /// on a row that applies to rests, with no value of its own on a row whose blank plays it.
    fn is_inherited(&self, name: &str, step: usize) -> bool {
        described(name).inherited
            && value(self.pattern, name, step).is_none()
            && (self.is_note(step) || self.applies_to_rests(name))
    }

    pub fn is_drum(&self) -> bool {
        self.pattern.is_drum()
    }

    pub fn scale_size(&self) -> Option<usize> {
        self.scale.as_ref().map(|scale| notes::scale_half_steps(self.setlist, scale).len())
    }

    fn section_rows(&self, section: &str) -> Vec<&'static str> {
        if section == KEYSWITCH_SECTION {
            if self.is_drum() && !described(PatternRowWords::KEYSWITCH).in_drum_patterns {
                return Vec::new();
            }
            return self.keyswitch_slots.iter().map(|slot| SLOT_ROWS[*slot]).collect();
        }
        let mut names = section_rows_of(section);
        if section == DRAW_APPLY {
            let filled: Vec<&str> = DRAW_NAMES
                .iter()
                .filter(|draw| {
                    self.song
                        .draws()
                        .iter()
                        .any(|(name, held)| name == *draw && held.has_filled_slot())
                })
                .copied()
                .collect();
            names = [DRAW_NOTE_ROWS, DRAW_VELOCITY_ROWS, DRAW_RESET_ROWS]
                .iter()
                .flat_map(|by_draw| {
                    filled.iter().filter_map(|draw| {
                        by_draw.iter().find(|(name, _)| name == draw).map(|(_, row)| *row)
                    })
                })
                .collect();
        }
        if self.is_drum() {
            names.retain(|row| described(row).in_drum_patterns);
        }
        names
    }

    pub(super) fn shown_sections(&self) -> Vec<&'static str> {
        RowSection::ALL
            .into_iter()
            .map(RowSection::word)
            .filter(|section| !self.section_rows(section).is_empty())
            .collect()
    }

    pub fn is_open(&self, section: &str) -> bool {
        self.open.is_open(section)
    }

    pub fn reachable_rows(&self) -> Vec<RowName> {
        let mut names =
            vec![RowName::Row(PatternRowWords::DEGREE), RowName::Row(PatternRowWords::OCTAVE)];
        for section in self.shown_sections() {
            names.push(RowName::Section(section));
            if self.is_open(section) {
                names.extend(self.section_rows(section).into_iter().map(RowName::Row));
            }
        }
        names
    }

    pub(super) fn every_row(&self) -> Vec<RowName> {
        let mut names =
            vec![RowName::Row(PatternRowWords::DEGREE), RowName::Row(PatternRowWords::OCTAVE)];
        for section in self.shown_sections() {
            names.push(RowName::Section(section));
            names.extend(self.section_rows(section).into_iter().map(RowName::Row));
        }
        names
    }

    pub(super) fn section_of(&self, row: &RowName) -> Option<&'static str> {
        match row {
            RowName::Section(section) => Some(section),
            RowName::Row(name) => RowSection::ALL
                .into_iter()
                .map(RowSection::word)
                .find(|section| section_rows_of(section).contains(name)),
        }
    }

    fn has_gauge(&self) -> bool {
        !self.is_drum()
    }

    pub(super) fn full_rows(&self) -> usize {
        self.scale_size().unwrap_or(GAUGE_ROWS_WITHOUT_SCALE)
    }

    fn visible_row_count(&self) -> usize {
        self.full_rows().min(self.gauge_rows.max(GAUGE_MIN_ROWS))
    }

    pub fn shown_degree(&self, step: usize) -> Option<i64> {
        let degree = value(self.pattern, PatternRowWords::DEGREE, step)?.as_i64()?;
        match self.scale_size() {
            Some(size) if self.has_gauge() => {
                Some((degree - MIN_DEGREE).rem_euclid(size as i64) + MIN_DEGREE)
            }
            _ => Some(degree),
        }
    }

    pub fn octave_shift(&self, step: usize) -> i64 {
        let Some(degree) =
            value(self.pattern, PatternRowWords::DEGREE, step).and_then(Data::as_whole)
        else {
            return 0;
        };
        match self.scale_size() {
            Some(size) if self.has_gauge() => (degree as i64 - MIN_DEGREE).div_euclid(size as i64),
            _ => 0,
        }
    }

    pub fn degree_limit(&self) -> usize {
        self.scale_size()
            .unwrap_or_else(|| notes::degree_limit(self.setlist, self.song, &self.name))
    }

    fn height(&self, row: &RowName) -> usize {
        self.labels(row).len()
    }

    fn rule_before(&self, row: &RowName) -> bool {
        matches!(row, RowName::Section(_))
    }

    fn rule_after(&self, row: &RowName) -> bool {
        match row {
            RowName::Section(_) => true,
            RowName::Row(name) => {
                *name == PatternRowWords::OCTAVE
                    || (*name == PatternRowWords::DEGREE && self.has_gauge())
            }
        }
    }

    fn is_heading(&self, row: &RowName) -> bool {
        matches!(row, RowName::Section(_))
    }

    pub fn slot_is_on(&self, slot: usize, step: usize) -> bool {
        value(self.pattern, PatternRowWords::KEYSWITCH, step)
            .and_then(Data::as_list)
            .is_some_and(|slots| slots.iter().any(|each| each.as_whole() == Some(slot as i128)))
    }

    fn applies_to_rests(&self, name: &str) -> bool {
        name == PatternRowWords::DEGREE
            || name == PatternRowWords::TIE
            || name == PatternRowWords::GRAB
            || name == PatternRowWords::SLIDE
            || CC_ROWS.contains(&name)
            || DRAW_NOTE_ROWS
                .iter()
                .chain(DRAW_VELOCITY_ROWS)
                .chain(DRAW_RESET_ROWS)
                .any(|(_, row)| *row == name)
            || STATEMENT_ROWS.iter().any(|(_, rows)| rows.contains(&name))
    }

    pub fn is_note(&self, step: usize) -> bool {
        notes::has_sound(self.pattern, step)
    }

    pub fn statement_place(name: &str) -> Option<(&'static str, usize)> {
        STATEMENT_ROWS.iter().find_map(|(kind, rows)| {
            rows.iter().position(|row| *row == name).map(|place| (*kind, place))
        })
    }

    /// The parts of a step's statement, or None if the step has no statement of this kind.
    pub fn statement(&self, kind: &str, step: usize) -> Option<Vec<Option<&'a Data>>> {
        let rows = STATEMENT_ROWS.iter().find(|(found, _)| *found == kind)?.1;
        let parts: Vec<Option<&Data>> =
            rows.iter().map(|row| value(self.pattern, row, step)).collect();
        parts[0]?;
        Some(parts)
    }

    pub fn blocked(&self, name: &str, step: usize) -> bool {
        if name == PatternRowWords::TIE {
            return self.is_note(step);
        }
        if name == PatternRowWords::TENSION
            || name == PatternRowWords::INVERSION
            || name == PatternRowWords::CHORD_SCALE
        {
            let chorded = name == PatternRowWords::CHORD_SCALE
                || value(self.pattern, PatternRowWords::CHORD, step).is_some();
            return !self.is_note(step) || !chorded;
        }
        if let Some((kind, place)) = Self::statement_place(name) {
            if kind == LfoWords::RESTART && step == 0 {
                return true;
            }
            if place == 0 {
                return false;
            }
            return self.statement(kind, step).is_none_or(|parts| parts[place].is_none());
        }
        !(self.is_note(step) || self.applies_to_rests(name))
    }
}
