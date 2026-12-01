// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's rows view: the pinned Degree gauge and Octave rows, then the rows in sections that open and
//! close, each row's cells per step, and the keys of the row the cursor is on.
//!
//! The step grid widget draws the rows view's grid; the rows view says what its parts hold.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::checking::plain_data;
use llamatron_model::schema::tables::file_format::{
    RegisterUse, Row, Section, TrackSetting, CC_ROWS, CHORD_SYMBOLS, DIVIDING_OPERATORS,
    DRAW_NAMES, DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS, GATE_LENGTH_CHOICES,
    OPERATORS, RESULT_COMPARISONS, STATEMENT_ROWS, VALUE_NAMES,
};
use llamatron_model::schema::tables::limits::MAX_GATE;
use llamatron_model::schema::tables::limits::MAX_OCTAVE;
use llamatron_model::schema::tables::limits::{MAX_STATEMENT_NUMBER, MIN_DEGREE};
use llamatron_model::schema::tables::rows::{RowDescription, ROW_DESCRIPTIONS};
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::characters;
use llamatron_names::file_format::LfoSetting;
use llamatron_names::file_format::StepStatement;
use llamatron_names::midi::MAX_MIDI_NUMBER;
#[cfg(test)]
use llamatron_names::spec;
use llamatron_names::{file_format, fill, words};
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{labels, legends, marks, named, reprs};

use crate::keybindings::{self as bindings, KeyClass};
use crate::music::patterns::{self, value};
use crate::pages::pattern::pattern_grid::StepSpan;
use crate::pages::pattern::pattern_grid::{LabelKind, RowLines, Rule, RuleKind};
use crate::pages::set::scale_page::scale_notes;
use crate::settings::{named_in, shown_octave};
use crate::ui::keys::KeyItem;
use crate::ui::text::cell_width;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::controls::vertical_gauge::VerticalGauge;
use crate::widgets::grids::step_grid::{GridPart, StepGrid};
use crate::widgets::panels::tree_view::OpenHeadings;

/// The sections open when the tracker starts.
pub const OPEN_AT_START: [&str; 2] = [words::BASICS, words::TIMING];
const SECTIONS: [&str; 10] = [
    words::BASICS,
    words::CHORD_SECTION,
    words::TIMING,
    words::KEYSWITCH_SECTION,
    words::ADVANCED,
    TrackSetting::CC,
    words::DRAW_APPLY,
    words::STOP_WHEN,
    words::RESTART_WHEN,
    words::MUTE_WHEN,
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
    let row = if crate::music::keyswitches::slot_of_row(row).is_some() {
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
        words::BASICS => vec![Row::ACCIDENTAL, Row::VELOCITY, Row::ACCENT],
        words::CHORD_SECTION => vec![
            Row::CHORD,
            Row::TENSION,
            Row::CHORD_SCALE,
            Row::INVERSION,
            Row::DOUBLE,
            Row::OMIT,
            Row::BASS,
            Row::BASS_OCTAVE,
        ],
        words::TIMING => vec![Row::TIE, Row::GATE, Row::DOT, Row::GLIDE],
        words::KEYSWITCH_SECTION => vec![Row::KEYSWITCH],
        words::ADVANCED => vec![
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
        words::DRAW_APPLY => draw_rows(),
        words::STOP_WHEN => statements(StepStatement::STOP),
        words::RESTART_WHEN => statements(LfoSetting::RESTART),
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
        if section == words::KEYSWITCH_SECTION {
            if self.is_drum() && !described(Row::KEYSWITCH).in_drum_patterns {
                return Vec::new();
            }
            return self
                .keyswitch_slots
                .iter()
                .map(|slot| crate::music::keyswitches::SLOT_ROWS[*slot])
                .collect();
        }
        let mut names = section_rows_of(section);
        if section == words::DRAW_APPLY {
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

    // A row's lines.

    pub fn labels(&self, row: &RowName) -> Vec<String> {
        match row {
            RowName::Section(section) => {
                let mark = if self.is_open(section) {
                    marks::MSG_SECTION_OPEN_MARK
                } else {
                    marks::MSG_SECTION_CLOSED_MARK
                };
                vec![named(
                    labels::MSG_SECTION_LABEL,
                    &[
                        (fill::MARK, mark.into()),
                        (
                            fill::NAME,
                            named_in(labels::MSG_SECTION_NAMES, section).as_str().into(),
                        ),
                    ],
                )]
            }
            RowName::Row(name) if *name == Row::DEGREE => {
                let label = if self.is_drum() {
                    marks::MSG_DRUM_LETTER_ROW.to_string()
                } else {
                    named_in(labels::MSG_ROW_LABELS, name)
                };
                if !self.has_gauge() {
                    return vec![label];
                }
                let names: Vec<String> = match &self.scale {
                    None => (MIN_DEGREE..=self.full_rows() as i64)
                        .map(|degree| degree.to_string())
                        .collect(),
                    Some(scale) => {
                        let root = patterns::scale_root(self.setlist, scale);
                        scale_notes(&root, &scale_kind(self.setlist, scale))
                            .split(characters::SPACE)
                            .map(str::to_string)
                            .collect()
                    }
                };
                let mut lines: Vec<String> = names
                    .into_iter()
                    .take(self.rows_shown())
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                lines.push(label);
                lines
            }
            RowName::Row(name) if crate::music::keyswitches::slot_of_row(name).is_some() => {
                let slot = crate::music::keyswitches::slot_of_row(name).unwrap_or(0);
                vec![self.slot_names.get(slot).cloned().unwrap_or_default()]
            }
            RowName::Row(name) if CC_ROWS.contains(name) => vec![self.cc_label(name)],
            RowName::Row(name) => vec![named_in(labels::MSG_ROW_LABELS, name)],
        }
    }

    fn cc_label(&self, name: &str) -> String {
        let label = named_in(labels::MSG_ROW_LABELS, name);
        let lane = CC_ROWS.iter().position(|row| *row == name).unwrap_or(0);
        let mut plays: Vec<(String, String)> = Vec::new();
        for (song, _, _, track) in
            crate::uses::clip_slots_naming(self.setlist, Section::PATTERNS, &self.name)
        {
            if !plays.contains(&(song.clone(), track.clone())) {
                plays.push((song, track));
            }
        }
        let mut numbers: Vec<Option<i64>> = Vec::new();
        for (song, track) in plays {
            let number = self
                .setlist
                .get_song(&song)
                .and_then(|song| song.get_track(&track))
                .and_then(|track| {
                    track
                        .get_written(TrackSetting::CC)
                        .and_then(Data::as_list)
                        .and_then(|lanes| lanes.get(lane))
                        .and_then(Data::as_whole)
                })
                .map(|whole| whole as i64);
            if !numbers.contains(&number) {
                numbers.push(number);
            }
        }
        if numbers.is_empty() {
            return label;
        }
        let number = match numbers.as_slice() {
            [None] => marks::MSG_CC_LANE_OFF.to_string(),
            [Some(number)] => number.to_string(),
            _ => marks::MSG_CC_LANE_VARIES.to_string(),
        };
        named(
            labels::MSG_CC_ROW_LABEL,
            &[
                (fill::LABEL, label.as_str().into()),
                (fill::NUMBER, number.as_str().into()),
            ],
        )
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

    /// Turn a keyswitch slot on a step on or off, the step's slots kept in order and none left out of the file.
    fn set_slot(&self, slot: usize, step: usize, on: bool) -> RowEdit {
        let mut slots: Vec<i128> = value(self.pattern, Row::KEYSWITCH, step)
            .and_then(Data::as_list)
            .map_or(Vec::new(), |held| {
                held.iter().filter_map(Data::as_whole).collect()
            });
        slots.retain(|each| *each != slot as i128);
        if on {
            slots.push(slot as i128);
        }
        slots.sort_unstable();
        let written =
            (!slots.is_empty()).then(|| Data::List(slots.into_iter().map(Data::Whole).collect()));
        RowEdit::write(Row::KEYSWITCH, written)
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

    pub fn cell_lines(&self, row: &RowName, step: usize) -> Vec<String> {
        let RowName::Row(name) = row else {
            return vec![String::new()];
        };
        if *name == Row::DEGREE && self.has_gauge() {
            let degree = self.shown_degree(step).unwrap_or(0);
            let mut lines = VerticalGauge::rising(degree, self.rows_shown()).cells();
            lines.push(self.cell_text(name, step));
            return lines;
        }
        if self.blocked(row, step) {
            let mut lines = vec![String::new(); self.height(row) - 1];
            lines.push(marks::MSG_BLOCKED_CELL.to_string());
            return lines;
        }
        vec![self.cell_text(name, step)]
    }

    fn cell_text(&self, name: &str, step: usize) -> String {
        if let Some(slot) = crate::music::keyswitches::slot_of_row(name) {
            if !self.is_note(step) && !self.on_rests(name) {
                return String::new();
            }
            let on = self.slot_is_on(slot, step);
            return if on {
                marks::MSG_TOGGLE_ON
            } else {
                marks::MSG_TOGGLE_OFF
            }
            .to_string();
        }
        // A statement's rows are none of the rows below, so its part is read first.
        if let Some((kind, place)) = Self::statement_place(name) {
            return match self.statement(kind, step) {
                None => marks::MSG_UNSET_MARK.to_string(),
                Some(parts) => parts[place].map(data_text).unwrap_or_default(),
            };
        }
        let held = value(self.pattern, name, step);
        let note = self.is_note(step);
        match name {
            _ if name == Row::DEGREE => self.degree_text(held, step),
            _ if name == Row::OCTAVE => {
                if !note {
                    return String::new();
                }
                let octave = held
                    .and_then(Data::as_whole)
                    .map_or(self.default_octave, |whole| whole as i64);
                shown_octave(self.setlist, octave + self.octave_shift(step)).to_string()
            }
            _ if name == Row::ACCIDENTAL
                || name == Row::GATE
                || name == Row::DOT
                || name == Row::INVERSION =>
            {
                if !note {
                    return String::new();
                }
                held.map(data_text).unwrap_or_default()
            }
            _ if [
                Row::ACCENT,
                Row::GLIDE,
                Row::TIE,
                Row::GRAB,
                Row::SLIDE,
                Row::BASS_OCTAVE,
            ]
            .contains(&name)
                || DRAW_RESET_ROWS.iter().any(|(_, row)| *row == name) =>
            {
                if !note && !self.on_rests(name) {
                    return String::new();
                }
                if held.is_some_and(Data::is_true) {
                    marks::MSG_TOGGLE_ON
                } else {
                    marks::MSG_TOGGLE_OFF
                }
                .to_string()
            }
            // A step adds the draw (1), subtracts it (-1) or neither (0); an older file's true reads as adding.
            _ if DRAW_NOTE_ROWS
                .iter()
                .chain(DRAW_VELOCITY_ROWS)
                .any(|(_, row)| *row == name) =>
            {
                draw_use_text(held)
            }
            _ if name == Row::TENSION => tension_text(held),
            _ if name == Row::CHORD_SCALE => {
                held.map_or(marks::MSG_UNSET_MARK.to_string(), |kind| {
                    title_words(&data_text(kind))
                        .chars()
                        .take(CELL_TEXT_WIDTH)
                        .collect()
                })
            }
            _ => {
                if !note && !self.on_rests(name) {
                    return String::new();
                }
                value_text(name, held)
            }
        }
    }

    /// The Degree cell: the degree as written, or with the gauge shown, the degree the gauge draws, marked where it
    /// stands over the rows shown.
    fn degree_text(&self, held: Option<&Data>, step: usize) -> String {
        if !self.has_gauge() {
            return held.map(data_text).unwrap_or_default();
        }
        let Some(degree) = self.shown_degree(step) else {
            return String::new();
        };
        let over = if degree > self.rows_shown() as i64 {
            marks::MSG_OVER_THE_TOP_MARK
        } else {
            ""
        };
        format!("{degree}{over}")
    }

    /// What kind of row a row is, by its name: the one place the rows view decides it, so that the keys a row shows
    /// and what each key does there always agree. A key alone cannot say the kind, since the kinds share their keys.
    fn kind_of(name: &str) -> RowKind {
        let draw_register = DRAW_NOTE_ROWS
            .iter()
            .chain(DRAW_VELOCITY_ROWS)
            .any(|(_, row)| *row == name);
        let toggled = [
            Row::ACCENT,
            Row::GLIDE,
            Row::TIE,
            Row::GRAB,
            Row::SLIDE,
            Row::BASS_OCTAVE,
        ];
        let cycled = [
            Row::ACCIDENTAL,
            Row::DOT,
            Row::INVERSION,
            Row::DOUBLE,
            Row::OMIT,
            Row::BASS,
        ];
        let chords = [Row::CHORD, Row::TENSION, Row::CHORD_SCALE];
        match name {
            _ if name == Row::DEGREE => RowKind::Degree,
            _ if name == Row::OCTAVE => RowKind::Octave,
            _ if cycled.contains(&name) || draw_register => RowKind::Cycle,
            _ if crate::music::keyswitches::slot_of_row(name).is_some() => RowKind::KeyswitchSlot,
            _ if toggled.contains(&name) => RowKind::Toggle,
            _ if DRAW_RESET_ROWS.iter().any(|(_, row)| *row == name) => RowKind::Toggle,
            _ if chords.contains(&name) => RowKind::Chord,
            _ if name == Row::GATE => RowKind::Gate,
            _ if Self::statement_place(name).is_some() => RowKind::Statement,
            _ => RowKind::Number,
        }
    }

    /// The keys of the cursor's row: a section heading's opening or closing, or the keys of the row's kind, each
    /// shown under the row's own key class.
    pub fn keys(&self, row: &RowName, step: usize) -> Vec<KeyItem> {
        let RowName::Row(name) = row else {
            let RowName::Section(section) = row else {
                unreachable!()
            };
            return vec![self.section_key(section)];
        };
        if self.blocked(row, step) {
            return Vec::new();
        }
        let kind = Self::kind_of(name);
        let class = kind.class(name);
        let place = RowPlace { row: name, step };
        let mut keys = Vec::new();
        for offer in kind.offers() {
            if (offer.on)(self, place) {
                keys.push((offer.shown)(self, KeyItem::of(class, offer.binding)));
            }
        }
        crate::ui::keys::in_order(class, keys)
    }

    /// A section heading's key: Space or ENTER opens it where closed and closes it where open.
    fn section_key(&self, section: &str) -> KeyItem {
        use bindings::SectionRow;
        let opens = if self.is_open(section) {
            &SectionRow::CLOSE
        } else {
            &SectionRow::OPEN
        };
        KeyItem::of(&SectionRow::CLASS, opens)
    }

    // The drawing.

    /// Each row with whether a rule is drawn over it.
    fn row_blocks(&self, rows: &[RowName]) -> Vec<(RowName, bool)> {
        let mut blocks = Vec::new();
        let mut after_rule = false;
        for row in rows {
            blocks.push((row.clone(), self.rule_before(row) && !after_rule));
            after_rule = self.rule_after(row);
        }
        blocks
    }

    fn rows_height(&self, rows: &[RowName]) -> usize {
        self.row_blocks(rows)
            .iter()
            .map(|(row, before)| {
                self.height(row) + usize::from(*before) + usize::from(self.rule_after(row))
            })
            .sum()
    }

    fn window_height(&self, rows: &[RowName]) -> usize {
        let first = rows.first().is_some_and(|row| self.rule_before(row));
        let last = rows.last().is_some_and(|row| self.rule_after(row));
        self.rows_height(rows) - usize::from(first) - usize::from(last)
    }

    /// The lines the grid always has besides the gauge's rows and the scrolled rows.
    fn fixed_lines(&self) -> usize {
        let pinned = self.rows_height(&[RowName::Row(Row::DEGREE), RowName::Row(Row::OCTAVE)]);
        let gauge = if self.has_gauge() {
            self.rows_shown()
        } else {
            0
        };
        LINES_AROUND_GRID + pinned - gauge
    }

    /// How many rows the gauge is drawn with: all of them where there's room, else what leaves room for the tallest scrolled row.
    pub fn fit_gauge(&mut self, screen_height: usize, header_lines: usize, legend_lines: usize) {
        let reachable = self.reachable();
        let scrolled = &reachable[PINNED_ROWS..];
        let tallest = scrolled
            .iter()
            .map(|row| self.window_height(&[scrolled[0].clone(), row.clone()]))
            .max()
            .unwrap_or(1);
        self.gauge_rows = self.full_rows();
        let room = screen_height as i64
            - header_lines as i64
            - STATUS_AND_RULE as i64
            - legend_lines as i64
            - self.fixed_lines() as i64
            - tallest as i64;
        self.gauge_rows = room.clamp(0, self.full_rows() as i64) as usize;
    }

    /// The lines the scrolled rows have under the pinned ones and the gauge.
    fn scroll_room(&self, height: usize) -> usize {
        let gauge = if self.has_gauge() {
            self.rows_shown()
        } else {
            0
        };
        (height as i64 - self.fixed_lines() as i64 - gauge as i64).max(1) as usize
    }

    /// The first scrolled row shown, moved from where it was only as far as keeps the cursor's row in sight.
    pub fn scrolled_first(&self, height: usize, cursor: usize, first: usize) -> usize {
        let reachable = self.reachable();
        let rows = &reachable[PINNED_ROWS..];
        let room = self.scroll_room(height);
        let place = cursor.checked_sub(PINNED_ROWS);
        let mut first = first;
        if let Some(place) = place {
            first = first.min(place);
        }
        first = first.min(rows.len().saturating_sub(1));
        while let Some(place) = place {
            if self.window_height(&rows[first..=place]) > room && first < place {
                first += 1;
            } else {
                break;
            }
        }
        first
    }

    /// The scrolled rows that fit under the pinned ones, from the first shown.
    pub fn shown_from(&self, height: usize, first: usize) -> Vec<RowName> {
        let reachable = self.reachable();
        let rows = &reachable[PINNED_ROWS..];
        let room = self.scroll_room(height);
        let first = first.min(rows.len().saturating_sub(1));
        let mut shown: Vec<RowName> = Vec::new();
        for row in &rows[first..] {
            let mut trial = shown.clone();
            trial.push(row.clone());
            if self.window_height(&trial) > room && !shown.is_empty() {
                break;
            }
            shown.push(row.clone());
        }
        shown
    }

    pub fn widest_label(&self) -> usize {
        self.every_row()
            .iter()
            .flat_map(|row| self.labels(row))
            .map(|label| cell_width(&label))
            .max()
            .unwrap_or(0)
            + LABEL_GAP
    }

    /// A row as the grid draws it: a section's heading as a label alone, or the row's labels and each step's cells, the
    /// cursor's line bold or reversed and its cell reversed.
    fn row_part(&self, row: &RowName, on_row: bool, view: &GridView<'_>) -> GridPart {
        let GridView {
            span: StepSpan { first, last, beats },
            step,
            ..
        } = *view;
        let labels = self.labels(row);
        let cursor_line = labels.len() - 1;
        let kinds: Vec<LabelKind> = (0..labels.len())
            .map(|number| {
                if !(on_row && number == cursor_line) {
                    LabelKind::Plain
                } else if self.marks_label(row) {
                    LabelKind::Reversed
                } else {
                    LabelKind::Bold
                }
            })
            .collect();
        let node = if self.marks_label(row) {
            RowLines {
                labels,
                label_kinds: kinds,
                heading: true,
                cells: Vec::new(),
                first,
                last,
                beats: Vec::new(),
                selected: None,
                blocked: Vec::new(),
            }
        } else {
            RowLines {
                labels,
                label_kinds: kinds,
                heading: false,
                cells: (first..last)
                    .map(|each| self.cell_lines(row, each))
                    .collect(),
                first,
                last,
                beats: beats.to_vec(),
                selected: on_row.then_some((step, cursor_line)),
                blocked: (first..last)
                    .filter(|each| self.blocked(row, *each))
                    .collect(),
            }
        };
        GridPart::Row(node)
    }

    /// A rule across the grid of a kind, with joints where the steps' edges meet it or without.
    fn rule(&self, kind: RuleKind, joints: Joints, view: &GridView<'_>) -> GridPart {
        let StepSpan { first, last, beats } = view.span;
        GridPart::Rule(Rule {
            kind,
            first,
            last,
            beats: beats.to_vec(),
            boxed: None,
            joints: joints == Joints::Drawn,
        })
    }

    /// The rule between two rows: plain and without joints between two headings, closing the steps over a heading,
    /// opening them under one, and an inner rule between two rows of steps.
    fn rule_between(
        &self,
        above: Option<&RowName>,
        below: &RowName,
        view: &GridView<'_>,
    ) -> GridPart {
        let heading_above = above.is_some_and(|row| self.marks_label(row));
        let heading_below = self.marks_label(below);
        if heading_above && heading_below {
            self.rule(RuleKind::Plain, Joints::LeftOut, view)
        } else if heading_below {
            self.rule(RuleKind::Closing, Joints::Drawn, view)
        } else if heading_above {
            self.rule(RuleKind::Opening, Joints::Drawn, view)
        } else {
            self.rule(RuleKind::Inner, Joints::Drawn, view)
        }
    }

    /// The grid as the step grid draws it: the rules, the Step row with the sounding step's number lit, the pinned rows
    /// and the scrolled rows given, a rule where a row asks for one.
    pub fn grid(&self, rows: &[RowName], cursor: &RowName, view: &GridView<'_>) -> StepGrid {
        StepGrid {
            parts: self.grid_parts(rows, cursor, view),
            first: view.span.first,
            last: view.span.last,
            beats: view.span.beats.to_vec(),
            sounding: view.sounding,
            label_width: view.label_width,
        }
    }

    /// The grid's parts, top to bottom.
    fn grid_parts(&self, rows: &[RowName], cursor: &RowName, view: &GridView<'_>) -> Vec<GridPart> {
        let mut parts = vec![
            self.rule(RuleKind::Top, Joints::Drawn, view),
            GridPart::StepNumbers,
        ];
        let mut all = vec![RowName::Row(Row::DEGREE), RowName::Row(Row::OCTAVE)];
        all.extend(rows.iter().cloned());
        let blocks = self.row_blocks(&all);
        for (number, (row, rule_before)) in blocks.iter().enumerate() {
            if *rule_before {
                let above = number.checked_sub(1).map(|before| &blocks[before].0);
                parts.push(self.rule_between(above, row, view));
            }
            parts.push(self.row_part(row, row == cursor, view));
            if self.rule_after(row) && number + 1 < blocks.len() {
                parts.push(self.rule_between(Some(row), &blocks[number + 1].0, view));
            }
        }
        let joints = if blocks.last().is_some_and(|(row, _)| self.marks_label(row)) {
            Joints::LeftOut
        } else {
            Joints::Drawn
        };
        parts.push(self.rule(RuleKind::Bottom, joints, view));
        parts
    }
}

/// How the rows view's grid is drawn: the steps on screen, the cursor's step, the label column's width, and the step
/// that sounds.
#[derive(Clone, Copy)]
pub struct GridView<'a> {
    pub span: StepSpan<'a>,
    pub step: usize,
    pub label_width: usize,
    pub sounding: Option<usize>,
}

/// Whether a rule has joints where the steps' edges meet it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Joints {
    Drawn,
    LeftOut,
}

fn scale_kind(setlist: &Setlist, name: &str) -> String {
    match setlist.get_named_scale(name) {
        Some(scale) => scale.get_kind().as_str().unwrap_or("").to_string(),
        _ => String::new(),
    }
}

/// A name as a title, its words apart: `Harmonic Minor`.
fn title_words(text: &str) -> String {
    as_title(&as_words(text))
}

/// What a key on a row of the rows view does to the pattern, which the editor makes as one change: values written on rows
/// of the cursor's step, a step's note erased, a statement stored, the number typed so far, whether the change continues
/// the one before, as a second digit typed into a cell does, a refusal to say, and a dialog to ask in.
#[derive(Default)]
pub struct RowEdit {
    pub writes: Vec<(String, Option<Data>)>,
    pub clear_sound: bool,
    pub statement: Option<(&'static str, Option<Data>)>,
    pub typed: Option<String>,
    pub continues: bool,
    pub refusal: Option<String>,
    pub asking: Option<RowAsking>,
}

/// What a row asks for in a dialog: a number in a range, or a length up to a most.
pub enum RowAsking {
    Number {
        row: String,
        title: String,
        value: i64,
        lowest: i64,
        highest: i64,
    },
    Length {
        row: String,
        title: String,
        value: String,
        most: Rational,
    },
    /// The Chord dialog, opened on one of its lists.
    Chord { opens_on: usize },
    /// A statement's part: a picker of its choices, or a prompt for its number.
    Statement(StatementAsking),
}

impl RowEdit {
    /// The edit that writes one value.
    fn write(row: &str, value: Option<Data>) -> RowEdit {
        RowEdit {
            writes: vec![(row.to_string(), value)],
            ..RowEdit::default()
        }
    }

    /// The edit that asks in a dialog before it writes.
    fn asking(asking: RowAsking) -> RowEdit {
        RowEdit {
            asking: Some(asking),
            ..RowEdit::default()
        }
    }

    /// The edit that clears the step's sound, its note and what goes with it.
    fn sound_cleared() -> RowEdit {
        RowEdit {
            clear_sound: true,
            ..RowEdit::default()
        }
    }
}

/// The kinds of row, each with its own keys and what they do.
#[derive(Clone, Copy)]
enum RowKind {
    Degree,
    Octave,
    /// Steps through a short list of choices: accidental, dot, inversion, doubling, a draw's register.
    Cycle,
    /// On or off at each step.
    Toggle,
    /// A keyswitch slot switched on or off at each step, among the step's keyswitches.
    KeyswitchSlot,
    /// Chosen in the Chord dialog.
    Chord,
    Gate,
    /// A number typed or stepped within the row's bounds, a CC's included.
    Number,
    /// A part of a step's statement.
    Statement,
}

/// A row by its name and the step the cursor is on.
#[derive(Clone, Copy)]
struct RowPlace<'a> {
    row: &'a str,
    step: usize,
}

/// One key of a kind of row: its binding, whether it is offered at the cursor's step, what it does there, and its
/// legend entry as the pattern shapes it.
struct RowOffer {
    binding: &'static bindings::Binding,
    on: fn(&Rows<'_>, RowPlace<'_>) -> bool,
    act: fn(&Rows<'_>, RowPlace<'_>, &RowKey<'_>) -> RowEdit,
    shown: fn(&Rows<'_>, KeyItem) -> KeyItem,
}

/// A key offered at every step of its kind of row.
fn anywhere(_: &Rows<'_>, _: RowPlace<'_>) -> bool {
    true
}

/// A key's legend entry as its binding gives it.
fn as_bound(_: &Rows<'_>, item: KeyItem) -> KeyItem {
    item
}

/// `[`, which makes the row's value less by one as its kind of row steps.
const LESS: RowOffer = RowOffer {
    binding: &bindings::PatternRow::LESS,
    on: anywhere,
    act: |rows, place, _| rows.nudge(place.row, place.step, -1),
    shown: as_bound,
};

/// `]`, which makes the row's value more by one as its kind of row steps.
const MORE: RowOffer = RowOffer {
    binding: &bindings::PatternRow::MORE,
    on: anywhere,
    act: |rows, place, _| rows.nudge(place.row, place.step, 1),
    shown: as_bound,
};

/// A key that steps the row to its next choice.
const fn next_choice(binding: &'static bindings::Binding) -> RowOffer {
    RowOffer {
        binding,
        on: anywhere,
        act: |rows, place, _| rows.nudge(place.row, place.step, 1),
        shown: as_bound,
    }
}

/// A key that takes the row's value out of the step, giving back its default.
const fn taken_out(binding: &'static bindings::Binding) -> RowOffer {
    RowOffer {
        binding,
        on: anywhere,
        act: |_, place, _| RowEdit::write(place.row, None),
        shown: as_bound,
    }
}

/// The Degree row's keys: a drum's note letters, or the digits of the scale's degrees with `[` and `]` and a note
/// switched on, and Bksp where a note is written.
static DEGREE_OFFERS: [RowOffer; 6] = [
    RowOffer {
        binding: &bindings::DegreeRow::NOTE,
        on: |rows, _| rows.is_drum(),
        act: |rows, place, pressed| rows.drum_note(place.step, pressed.key),
        shown: as_bound,
    },
    RowOffer {
        binding: &bindings::DegreeRow::DEGREE,
        on: |rows, _| !rows.is_drum(),
        act: |rows, place, pressed| rows.degree_typed(place.step, pressed),
        shown: |rows, item| rows.degree_digits(item),
    },
    RowOffer {
        on: |rows, _| !rows.is_drum(),
        ..LESS
    },
    RowOffer {
        on: |rows, _| !rows.is_drum(),
        ..MORE
    },
    RowOffer {
        binding: &bindings::DegreeRow::TOGGLE_NOTE,
        on: |rows, _| !rows.is_drum(),
        act: |rows, place, _| rows.note_switched(place.step),
        shown: as_bound,
    },
    RowOffer {
        binding: &bindings::DegreeRow::CLEAR,
        on: |rows, place| rows.is_note(place.step),
        act: |_, _, _| RowEdit::sound_cleared(),
        shown: as_bound,
    },
];

/// The Octave row's keys: its digits, as the set's octave labels show them, `[` and `]`, and its default.
static OCTAVE_OFFERS: [RowOffer; 4] = [
    RowOffer {
        binding: &bindings::OctaveRow::TYPE,
        on: anywhere,
        act: |rows, _, pressed| rows.octave_typed(pressed),
        shown: |rows, item| rows.octave_digits(item),
    },
    LESS,
    MORE,
    taken_out(&bindings::OctaveRow::DEFAULT),
];

/// A Cycle row's keys: the next choice, `[` and `]`, and Bksp.
static CYCLE_OFFERS: [RowOffer; 4] = [
    next_choice(&bindings::CycleRow::NEXT),
    LESS,
    MORE,
    taken_out(&bindings::CycleRow::CLEAR),
];

/// A toggle row's keys: Space or ENTER turns it over, and Bksp turns it off.
static TOGGLE_OFFERS: [RowOffer; 2] = [
    RowOffer {
        binding: &bindings::ToggleRow::TOGGLE,
        on: anywhere,
        act: |rows, place, _| rows.toggle(place.row, place.step),
        shown: as_bound,
    },
    RowOffer {
        binding: &bindings::ToggleRow::CLEAR,
        on: anywhere,
        act: |_, place, _| RowEdit::write(place.row, Some(Data::Bool(false))),
        shown: as_bound,
    },
];

/// A keyswitch slot's row's keys: Space or ENTER switches the slot at the step, and Bksp switches it off.
static KEYSWITCH_SLOT_OFFERS: [RowOffer; 2] = [
    RowOffer {
        binding: &bindings::ToggleRow::TOGGLE,
        on: anywhere,
        act: |rows, place, _| rows.slot_switched(place),
        shown: as_bound,
    },
    RowOffer {
        binding: &bindings::ToggleRow::CLEAR,
        on: anywhere,
        act: |rows, place, _| rows.slot_off(place),
        shown: as_bound,
    },
];

/// A chord row's keys: ENTER opens the Chord dialog on the row's list, the next choice, `[` and `]`, and Bksp.
static CHORD_OFFERS: [RowOffer; 5] = [
    RowOffer {
        binding: &bindings::ChordRow::CHOOSE,
        on: anywhere,
        act: |_, place, _| chord_asked(place.row),
        shown: as_bound,
    },
    next_choice(&bindings::ChordRow::NEXT),
    LESS,
    MORE,
    taken_out(&bindings::ChordRow::CLEAR),
];

/// The Gate row's keys: `[` and `]`, a length asked for up to the row's most, and one step.
static GATE_OFFERS: [RowOffer; 4] = [
    LESS,
    MORE,
    RowOffer {
        binding: &bindings::GateRow::TYPE,
        on: anywhere,
        act: |rows, place, _| rows.gate_asked(place),
        shown: as_bound,
    },
    taken_out(&bindings::GateRow::ONE_STEP),
];

/// A number row's keys: digits typed into the cell, `[` and `]`, a number asked for within the row's bounds, and its
/// default.
static NUMBER_OFFERS: [RowOffer; 5] = [
    RowOffer {
        binding: &bindings::NumberRow::TYPE,
        on: anywhere,
        act: |_, place, pressed| number_typed(place.row, pressed),
        shown: as_bound,
    },
    LESS,
    MORE,
    RowOffer {
        binding: &bindings::NumberRow::ASK,
        on: anywhere,
        act: |rows, place, _| rows.number_asked(place),
        shown: as_bound,
    },
    taken_out(&bindings::NumberRow::DEFAULT),
];

/// A statement row's keys: ENTER picks its part's choice or asks for its number, the next choice, `[` and `]`, and Bksp
/// clears its part of the statement.
static STATEMENT_OFFERS: [RowOffer; 5] = [
    RowOffer {
        binding: &bindings::StatementRow::CHOOSE,
        on: anywhere,
        act: |rows, place, _| rows.statement_asking(place),
        shown: as_bound,
    },
    next_choice(&bindings::StatementRow::NEXT),
    LESS,
    MORE,
    RowOffer {
        binding: &bindings::StatementRow::CLEAR,
        on: anywhere,
        act: |rows, place, _| rows.statement_part(place.row, place.step, None),
        shown: as_bound,
    },
];

impl RowKind {
    /// The kind's keys, each with where it is offered and what it does, in the legend's order.
    fn offers(self) -> &'static [RowOffer] {
        match self {
            RowKind::Degree => &DEGREE_OFFERS,
            RowKind::Octave => &OCTAVE_OFFERS,
            RowKind::Cycle => &CYCLE_OFFERS,
            RowKind::Toggle => &TOGGLE_OFFERS,
            RowKind::KeyswitchSlot => &KEYSWITCH_SLOT_OFFERS,
            RowKind::Chord => &CHORD_OFFERS,
            RowKind::Gate => &GATE_OFFERS,
            RowKind::Number => &NUMBER_OFFERS,
            RowKind::Statement => &STATEMENT_OFFERS,
        }
    }

    /// The key class a row of the kind shows its keys under, which names the row in the help.
    fn class(self, row: &str) -> &'static KeyClass {
        match self {
            RowKind::Degree => &bindings::DegreeRow::CLASS,
            RowKind::Octave => &bindings::OctaveRow::CLASS,
            RowKind::Cycle => cycle_class(row),
            RowKind::Toggle | RowKind::KeyswitchSlot => toggle_class(row),
            RowKind::Chord => chord_class(row),
            RowKind::Gate => &bindings::GateRow::CLASS,
            RowKind::Number => number_class(row),
            RowKind::Statement => &bindings::StatementRow::CLASS,
        }
    }
}

/// The Chord dialog opened on a chord row's own list.
fn chord_asked(row: &str) -> RowEdit {
    use crate::dialogs::chord::{QUALITY_LIST, SCALE_LIST, TENSION_LIST};
    let opens_on = match row {
        _ if row == Row::TENSION => TENSION_LIST,
        _ if row == Row::CHORD_SCALE => SCALE_LIST,
        _ => QUALITY_LIST,
    };
    RowEdit::asking(RowAsking::Chord { opens_on })
}

/// A digit typed into a number row's cell, within the row's bounds.
fn number_typed(row: &str, pressed: &RowKey<'_>) -> RowEdit {
    let (lowest, highest) = number_range(row);
    let digits = typed_number(pressed.typed, pressed.key, lowest, highest);
    typed_into(digits, |number| {
        RowEdit::write(row, Some(Data::whole(number)))
    })
}

/// The key class a Cycle row's keys are shown under, which names its row in the help.
fn cycle_class(name: &str) -> &'static KeyClass {
    use bindings::{AccidentalRow, CycleRow, DotRow, InversionRow, RegisterRow};
    match name {
        _ if name == Row::ACCIDENTAL => &AccidentalRow::CLASS,
        _ if name == Row::DOT => &DotRow::CLASS,
        _ if name == Row::INVERSION => &InversionRow::CLASS,
        _ if [Row::DOUBLE, Row::OMIT, Row::BASS].contains(&name) => &CycleRow::CLASS,
        _ => &RegisterRow::CLASS,
    }
}

/// The key class a toggle row's keys are shown under.
fn toggle_class(name: &str) -> &'static KeyClass {
    use bindings::{
        AccentRow, DrawResetRow, GlideRow, GrabRow, KeyswitchSlotRow, SlideRow, TieRow, ToggleRow,
    };
    match name {
        _ if crate::music::keyswitches::slot_of_row(name).is_some() => &KeyswitchSlotRow::CLASS,
        _ if name == Row::ACCENT => &AccentRow::CLASS,
        _ if name == Row::GLIDE => &GlideRow::CLASS,
        _ if name == Row::TIE => &TieRow::CLASS,
        _ if name == Row::GRAB => &GrabRow::CLASS,
        _ if name == Row::SLIDE => &SlideRow::CLASS,
        _ if name == Row::BASS_OCTAVE => &ToggleRow::CLASS,
        _ => &DrawResetRow::CLASS,
    }
}

/// The key class a chord row's keys are shown under.
fn chord_class(name: &str) -> &'static KeyClass {
    use bindings::{ChordRow, ChordScaleRow, TensionRow};
    match name {
        _ if name == Row::CHORD => &ChordRow::CLASS,
        _ if name == Row::TENSION => &TensionRow::CLASS,
        _ => &ChordScaleRow::CLASS,
    }
}

/// The key class a number row's keys are shown under: a CC's own, or the plain number row's.
fn number_class(name: &str) -> &'static KeyClass {
    use bindings::{CcRow, NumberRow};
    if CC_ROWS.contains(&name) {
        &CcRow::CLASS
    } else {
        &NumberRow::CLASS
    }
}

/// A key pressed on a row: its binding, the key as typed, and the digits typed into the cell so far.
pub struct RowKey<'a> {
    pub item: &'a KeyItem,
    pub key: &'a str,
    pub typed: &'a str,
}

impl<'a> Rows<'a> {
    /// What a key on a row does at a step.
    pub fn edit(&self, row: &str, step: usize, pressed: &RowKey<'_>) -> RowEdit {
        let place = RowPlace { row, step };
        let offers = Self::kind_of(row).offers();
        match offers.iter().find(|offer| pressed.item.is(offer.binding)) {
            Some(offer) => (offer.act)(self, place, pressed),
            None => RowEdit::default(),
        }
    }

    /// A drum's note written by its letter.
    fn drum_note(&self, step: usize, key: &str) -> RowEdit {
        let note = Data::text(&key.to_uppercase());
        self.with_note(step, RowEdit::write(Row::DEGREE, Some(note)))
    }

    /// A digit typed into the Degree row's cell, up to the scale's last degree.
    fn degree_typed(&self, step: usize, pressed: &RowKey<'_>) -> RowEdit {
        let limit = self.degree_limit() as i64;
        let digits = typed_number(pressed.typed, pressed.key, MIN_DEGREE, limit);
        typed_into(digits, |number| {
            self.with_note(step, RowEdit::write(Row::DEGREE, Some(Data::whole(number))))
        })
    }

    /// A note switched on at the scale's first degree, or off where one is written.
    fn note_switched(&self, step: usize) -> RowEdit {
        if self.is_note(step) {
            return RowEdit::sound_cleared();
        }
        let first = RowEdit::write(Row::DEGREE, Some(Data::whole(MIN_DEGREE)));
        self.with_note(step, first)
    }

    /// The Degree row's digits as the legend names them: the scale's degrees, from the first to its last.
    fn degree_digits(&self, item: KeyItem) -> KeyItem {
        use bindings::DegreeRow;
        let limit = self.degree_limit();
        let digits: Vec<&'static str> = if limit > DIGIT_KEYS.len() {
            crate::ui::keys::keys_of(&DegreeRow::DEGREE.keys)
        } else {
            DIGIT_KEYS[..limit].to_vec()
        };
        let label = named(
            legends::MSG_DIGITS_RANGE_LABEL,
            &[(fill::LOW, MIN_DEGREE.into()), (fill::HIGH, limit.into())],
        );
        item.with_keys(digits).named(&label)
    }

    /// The Octave row's lowest and highest octave, as its description bounds it.
    fn octave_range() -> (i64, i64) {
        let described = described(Row::OCTAVE);
        (
            described.lowest.unwrap_or(0),
            described.highest.unwrap_or(MAX_OCTAVE),
        )
    }

    /// The Octave row's digits as the legend names them: from 0 to its highest octave, as the set's octave labels show
    /// it.
    fn octave_digits(&self, item: KeyItem) -> KeyItem {
        let (_, highest) = Self::octave_range();
        let label = named(
            legends::MSG_DIGITS_RANGE_LABEL,
            &[
                (fill::LOW, "0".into()),
                (fill::HIGH, shown_octave(self.setlist, highest).into()),
            ],
        );
        item.named(&label)
    }

    /// A digit typed into the Octave row's cell, as the set's octave labels show it.
    fn octave_typed(&self, pressed: &RowKey<'_>) -> RowEdit {
        let (lowest, highest) = Self::octave_range();
        let shown = |octave| shown_octave(self.setlist, octave);
        let digits = typed_number(pressed.typed, pressed.key, shown(lowest), shown(highest));
        typed_into(digits, |number| {
            let stored = number - shown(0);
            RowEdit::write(Row::OCTAVE, Some(Data::whole(stored)))
        })
    }

    /// A keyswitch slot switched over at the step.
    fn slot_switched(&self, place: RowPlace<'_>) -> RowEdit {
        let Some(slot) = crate::music::keyswitches::slot_of_row(place.row) else {
            return RowEdit::default();
        };
        self.set_slot(slot, place.step, !self.slot_is_on(slot, place.step))
    }

    /// A keyswitch slot switched off at the step.
    fn slot_off(&self, place: RowPlace<'_>) -> RowEdit {
        let Some(slot) = crate::music::keyswitches::slot_of_row(place.row) else {
            return RowEdit::default();
        };
        let switched_off = false;
        self.set_slot(slot, place.step, switched_off)
    }

    /// The prompt for the Gate row's length at the step, up to the row's most.
    fn gate_asked(&self, place: RowPlace<'_>) -> RowEdit {
        let most = described(place.row)
            .most
            .map_or(Rational::whole(i128::from(MAX_GATE)), |most| {
                Rational::whole(most as i128)
            });
        let shown = value(self.pattern, place.row, place.step)
            .and_then(Data::as_str)
            .unwrap_or_default()
            .to_string();
        RowEdit::asking(RowAsking::Length {
            row: place.row.to_string(),
            title: llamatron_strings::messages::MSG_GATE_PROMPT.to_string(),
            value: shown,
            most,
        })
    }

    /// The prompt for a number row's number at the step, within the row's bounds.
    fn number_asked(&self, place: RowPlace<'_>) -> RowEdit {
        let row = place.row;
        let (lowest, highest) = number_range(row);
        let label = named_in(labels::MSG_ROW_LABELS, row);
        let title = named(
            llamatron_strings::messages::MSG_NUMBER_PROMPT,
            &[
                (fill::ROW, label.as_str().into()),
                (fill::LOW, lowest.into()),
                (fill::HIGH, highest.into()),
            ],
        );
        let now = value(self.pattern, row, place.step)
            .and_then(Data::as_whole)
            .map_or(number_default(row), |whole| whole as i64);
        RowEdit::asking(RowAsking::Number {
            row: row.to_string(),
            title,
            value: now,
            lowest,
            highest,
        })
    }

    /// A new note made with what every note has: an octave, and no tie, since a tie only holds the note before it.
    fn with_note(&self, step: usize, mut edit: RowEdit) -> RowEdit {
        if value(self.pattern, Row::TIE, step).is_some_and(|tie| tie.is_true()) {
            edit.writes
                .push((Row::TIE.to_string(), Some(Data::Bool(false))));
        }
        if value(self.pattern, Row::OCTAVE, step).is_none() {
            edit.writes.push((
                Row::OCTAVE.to_string(),
                Some(Data::whole(self.default_octave)),
            ));
        }
        edit
    }

    /// Turn a row's value on or off: a grab on an empty step gives it a note first, and a keyswitch slot's row adds or takes
    /// its slot from the step's keyswitches.
    fn toggle(&self, row: &str, step: usize) -> RowEdit {
        let on = value(self.pattern, row, step).is_some_and(|value| value.is_true());
        let mut edit = RowEdit::default();
        if row == Row::GRAB && !on && !self.is_note(step) {
            let note = if self.is_drum() {
                Data::text(DRUM_GRAB_NOTE)
            } else {
                Data::whole(MIN_DEGREE)
            };
            edit = self.with_note(step, RowEdit::write(Row::DEGREE, Some(note)));
        }
        edit.writes.push((row.to_string(), Some(Data::Bool(!on))));
        edit
    }

    /// Make a row's value less or more by one, as each kind of row steps.
    fn nudge(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let held = value(self.pattern, row, step).cloned();
        if row == Row::DEGREE {
            return self.nudge_degree(step, offset);
        }
        if row == Row::OCTAVE {
            let described = described(Row::OCTAVE);
            let now = held
                .as_ref()
                .and_then(Data::as_whole)
                .map_or(self.default_octave, |whole| whole as i64);
            let moved = (now + offset).clamp(
                described.lowest.unwrap_or(0),
                described.highest.unwrap_or(MAX_OCTAVE),
            );
            return RowEdit::write(row, Some(Data::whole(moved)));
        }
        if row == Row::GATE {
            return RowEdit::write(
                row,
                Some(Data::text(&self.next_gate(held.as_ref(), offset))),
            );
        }
        if Self::statement_place(row).is_some() {
            return self.nudge_statement(row, step, offset);
        }
        if row == Row::CHORD || row == Row::TENSION || row == Row::CHORD_SCALE {
            let options = chord_options(row);
            let shown = held.as_ref().map(data_text);
            let place = options
                .iter()
                .position(|option| option.as_ref().map(data_text) == shown)
                .unwrap_or(0) as i64;
            let moved = (place + offset).clamp(0, options.len() as i64 - 1) as usize;
            return RowEdit::write(row, options[moved].clone());
        }
        let described = described(row);
        if !described.choices.is_empty() {
            // A row of a few fixed choices goes round them, its blank first.
            let mut choices = vec![described.blank];
            choices.extend(described.choices.iter().copied());
            let blank = plain_data(&described.blank);
            let now = held.unwrap_or(blank);
            let place = choices
                .iter()
                .position(|choice| plain_data(choice) == now)
                .unwrap_or(0) as i64;
            let moved = (place + offset).rem_euclid(choices.len() as i64) as usize;
            let chosen = plain_data(&choices[moved]);
            return RowEdit::write(row, (!chosen.is_null()).then_some(chosen));
        }
        let (lowest, highest) = number_range(row);
        let now = held
            .as_ref()
            .and_then(Data::as_whole)
            .map_or(number_default(row), |whole| whole as i64);
        RowEdit::write(
            row,
            Some(Data::Whole((now + offset).clamp(lowest, highest) as i128)),
        )
    }

    /// Move the degree a step along the scale, stopping at the top or bottom of a known scale and saying so, a degree past the
    /// scale written back within it with its octave moved to match.
    fn nudge_degree(&self, step: usize, offset: i64) -> RowEdit {
        let Some(size) = self.scale_size() else {
            let now = value(self.pattern, Row::DEGREE, step)
                .and_then(Data::as_i64)
                .unwrap_or(0);
            let moved = (now + offset).clamp(MIN_DEGREE, self.degree_limit() as i64);
            return self.with_note(step, RowEdit::write(Row::DEGREE, Some(Data::whole(moved))));
        };
        let size = size as i64;
        let mut edit = RowEdit::default();
        let degree = match self.shown_degree(step) {
            None => MIN_DEGREE,
            Some(current) => {
                let degree = current + offset;
                let scale = self.scale.clone().unwrap_or_default();
                if degree > size {
                    edit.refusal = Some(named(
                        llamatron_strings::errors::ERR_TOP_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    ));
                    size
                } else if degree < MIN_DEGREE {
                    edit.refusal = Some(named(
                        llamatron_strings::errors::ERR_BOTTOM_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    ));
                    MIN_DEGREE
                } else {
                    degree
                }
            }
        };
        let shift = self.octave_shift(step);
        if shift != 0 {
            let now = value(self.pattern, Row::OCTAVE, step)
                .and_then(Data::as_whole)
                .map_or(self.default_octave, |whole| whole as i64);
            edit.writes
                .push((Row::OCTAVE.to_string(), Some(Data::whole(now + shift))));
        }
        edit.writes
            .push((Row::DEGREE.to_string(), Some(Data::whole(degree))));
        let mut filled = self.with_note(step, RowEdit::default());
        // The octave just written stands, where filling in would give a blank one the default.
        filled
            .writes
            .retain(|(row, _)| !(row == Row::OCTAVE && shift != 0));
        edit.writes.extend(filled.writes);
        edit
    }

    /// The next plain length longer or shorter than a gate is now, the pattern's step being a blank gate's length.
    fn next_gate(&self, held: Option<&Data>, offset: i64) -> String {
        let step = self
            .pattern
            .get_written(file_format::SetlistSetting::STEP_SIZE)
            .or_else(|| {
                self.setlist
                    .get_written(file_format::SetlistSetting::STEP_SIZE)
            })
            .and_then(Data::as_str)
            .and_then(|text| Rational::parse(text).ok())
            .unwrap_or_else(|| Rational::new(1, DEFAULT_STEP_DIVISOR));
        let now = held
            .and_then(Data::as_str)
            .and_then(|text| Rational::parse(text).ok())
            .unwrap_or(step);
        let lengths: Vec<Rational> = GATE_LENGTH_CHOICES
            .iter()
            .filter_map(|length| Rational::parse(length).ok())
            .collect();
        let chosen = if offset > 0 {
            lengths
                .iter()
                .find(|length| **length > now)
                .copied()
                .unwrap_or(lengths[lengths.len() - 1])
        } else {
            lengths
                .iter()
                .rev()
                .find(|length| **length < now)
                .copied()
                .unwrap_or(lengths[0])
        };
        chosen.to_string()
    }

    /// Step a statement's part to its next or last choice, or its number up or down, stopping at each end.
    fn nudge_statement(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let Some((kind, place)) = Self::statement_place(row) else {
            return RowEdit::default();
        };
        let statement = self.whole_statement(kind, step);
        let part = STATEMENT_PART_NAMES[place];
        let current = statement
            .as_ref()
            .and_then(|statement| statement.get(part))
            .cloned();
        if let Some(choices) = part_choices(part) {
            let Some(at) = choices.iter().position(|choice| *choice == current) else {
                return RowEdit::default();
            };
            let moved = at as i64 + offset;
            if moved < 0 || moved >= choices.len() as i64 {
                return RowEdit::default();
            }
            return self.statement_part(row, step, choices[moved as usize].clone());
        }
        let number = match current.as_ref() {
            Some(Data::Text(name)) if VALUE_NAMES.contains(&name.as_str()) => 0,
            Some(value) => value.as_i64().unwrap_or(0) + offset,
            None => return RowEdit::default(),
        };
        if number.abs() > MAX_STATEMENT_NUMBER {
            return RowEdit::default();
        }
        self.statement_part(row, step, Some(Data::whole(number)))
    }

    /// A step's statement of a kind as one mapping of its parts, or None where it names no register.
    fn whole_statement(&self, kind: &str, step: usize) -> Option<Data> {
        let parts = self.statement(kind, step)?;
        let pairs = parts
            .iter()
            .zip(STATEMENT_PART_NAMES)
            .filter_map(|(value, part)| value.map(|value| (Data::text(part), value.clone())))
            .collect();
        Some(Data::Map(pairs))
    }

    /// The edit that gives the cursor's step a row's part of its statement: a register starts a statement where there is
    /// none and no register takes it away, an operator keeps the parts it still takes, and nothing divides by zero.
    fn statement_part(&self, row: &str, step: usize, chosen: Option<Data>) -> RowEdit {
        let Some((kind, place)) = Self::statement_place(row) else {
            return RowEdit::default();
        };
        let change = StatementChange {
            kind,
            part: STATEMENT_PART_NAMES[place],
            statement: self.whole_statement(kind, step),
        };
        change.given(chosen)
    }

    /// What ENTER on a statement's row asks: one of its part's choices in a picker, or its number in a prompt; nothing
    /// where the step has no statement yet and the part is not the one that starts it.
    fn statement_asking(&self, place: RowPlace<'_>) -> RowEdit {
        let Some((kind, spot)) = Self::statement_place(place.row) else {
            return RowEdit::default();
        };
        let part = STATEMENT_PART_NAMES[spot];
        let statement = self.whole_statement(kind, place.step);
        if statement.is_none() && part != file_format::StatementPart::REGISTER {
            return RowEdit::default();
        }
        let current = statement
            .as_ref()
            .and_then(|statement| statement.get(part))
            .cloned();
        let label = named_in(labels::MSG_ROW_LABELS, place.row);
        let choices = part_choices(part);
        let title = if choices.is_some() {
            label
        } else {
            named(
                llamatron_strings::messages::MSG_NUMBER_PROMPT,
                &[
                    (fill::ROW, label.as_str().into()),
                    (fill::LOW, (-MAX_STATEMENT_NUMBER).into()),
                    (fill::HIGH, MAX_STATEMENT_NUMBER.into()),
                ],
            )
        };
        RowEdit::asking(RowAsking::Statement(StatementAsking {
            title,
            change: StatementChange {
                kind,
                part,
                statement,
            },
            choices,
            current,
        }))
    }
}

/// The choices a statement's part steps through and its picker lists, in order: the draw it tests (none first), its
/// operator, or its comparison; None for a part that holds a number.
fn part_choices(part: &str) -> Option<Vec<Option<Data>>> {
    let texts = |names: &[&str]| -> Vec<Option<Data>> {
        names.iter().map(|name| Some(Data::text(name))).collect()
    };
    match part {
        file_format::StatementPart::REGISTER => {
            let mut choices = vec![None];
            choices.extend(texts(DRAW_NAMES));
            Some(choices)
        }
        file_format::StatementPart::OPERATOR => Some(texts(OPERATORS)),
        file_format::StatementPart::COMPARISON => Some(texts(RESULT_COMPARISONS)),
        _ => None,
    }
}

/// A step's statement of a kind and the part of it a row holds, before that part is given a value.
#[derive(Clone)]
pub struct StatementChange {
    kind: &'static str,
    part: &'static str,
    statement: Option<Data>,
}

/// What ENTER on a statement's row asks: the dialog's title, the change it makes, the part's choices (None where the
/// part holds a number), and the value it holds now.
pub struct StatementAsking {
    pub title: String,
    pub change: StatementChange,
    pub choices: Option<Vec<Option<Data>>>,
    pub current: Option<Data>,
}

impl StatementAsking {
    /// The choices as the picker shows them, an empty one as `(none)`.
    pub fn shown_choices(&self) -> Vec<String> {
        let choices = self.choices.as_deref().unwrap_or_default();
        choices
            .iter()
            .map(|choice| {
                choice
                    .as_ref()
                    .map_or(marks::MSG_NONE_SHOWN.to_string(), data_text)
            })
            .collect()
    }

    /// Where the value held now stands among the choices, the first where it is none of them.
    pub fn current_place(&self) -> usize {
        let choices = self.choices.as_deref().unwrap_or_default();
        choices
            .iter()
            .position(|choice| *choice == self.current)
            .unwrap_or(0)
    }

    /// The value held now, as the prompt shows it to be typed over.
    pub fn current_text(&self) -> String {
        self.current.as_ref().map(data_text).unwrap_or_default()
    }
}

impl StatementChange {
    /// The edit that gives the statement's part a value: a register starts a statement where there is none and no
    /// register takes it away, an operator keeps the parts it still takes, and nothing divides by zero.
    pub fn given(&self, chosen: Option<Data>) -> RowEdit {
        let (kind, part) = (self.kind, self.part);
        let stored = match (part, self.statement.clone(), chosen) {
            (file_format::StatementPart::REGISTER, _, None) => None,
            (file_format::StatementPart::REGISTER, None, Some(register)) => {
                Some(crate::pages::pattern::statements::new_statement(
                    register.as_str().unwrap_or_default(),
                ))
            }
            (_, None, _) => return RowEdit::default(),
            (file_format::StatementPart::OPERATOR, Some(statement), Some(operator)) => {
                Some(crate::pages::pattern::statements::with_operator(
                    &statement,
                    operator.as_str().unwrap_or_default(),
                ))
            }
            (_, Some(statement), None) => Some(statement),
            (part, Some(statement), Some(value)) => {
                let operator = statement
                    .get(file_format::StatementPart::OPERATOR)
                    .and_then(Data::as_str)
                    .unwrap_or_default();
                if part == file_format::StatementPart::VALUE
                    && DIVIDING_OPERATORS.contains(&operator)
                    && value == Data::Whole(0)
                {
                    return RowEdit {
                        refusal: Some(
                            llamatron_strings::errors::ERR_CANNOT_DIVIDE_BY_ZERO.to_string(),
                        ),
                        ..RowEdit::default()
                    };
                }
                Some(crate::pages::pattern::statements::with_part(
                    &statement, part, value,
                ))
            }
        };
        RowEdit {
            statement: Some((kind, stored)),
            ..RowEdit::default()
        }
    }
}

/// The parts of a statement in the order its five rows hold them.
const STATEMENT_PART_NAMES: [&str; 5] = [
    file_format::StatementPart::REGISTER,
    file_format::StatementPart::OPERATOR,
    file_format::StatementPart::VALUE,
    file_format::StatementPart::COMPARISON,
    file_format::StatementPart::AGAINST,
];
/// The note a grab on an empty step of a drum pattern plays.
const DRUM_GRAB_NOTE: &str = "C";

/// A row's lowest and highest number, as its description says.
fn number_range(row: &str) -> (i64, i64) {
    let described = described(row);
    (
        described.lowest.unwrap_or(0),
        described.highest.unwrap_or(MAX_MIDI_NUMBER),
    )
}

/// The number a blank step of a row plays as, where a nudge starts.
fn number_default(row: &str) -> i64 {
    match described(row).default.as_ref().map(plain_data) {
        Some(Data::Whole(whole)) => whole as i64,
        _ => 0,
    }
}

/// The options a chord row steps through, none first: the chord symbols, each tension alone, or each kind of scale.
fn chord_options(row: &str) -> Vec<Option<Data>> {
    let mut options = vec![None];
    if row == Row::CHORD {
        options.extend(CHORD_SYMBOLS.iter().map(|symbol| {
            Some(
                symbol
                    .parse::<i128>()
                    .map_or_else(|_| Data::text(symbol), Data::Whole),
            )
        }));
    } else if row == Row::TENSION {
        options.extend(
            described(row)
                .choices
                .iter()
                .map(|tension| Some(Data::List(vec![plain_data(tension)]))),
        );
    } else {
        options.extend(
            crate::tables::choices::SCALE_TYPES_IN_ORDER
                .iter()
                .map(|kind| Some(Data::text(kind))),
        );
    }
    options
}

/// A draw's use at a step: it adds the draw (1), subtracts it (-1) or neither (0); an older file's true reads as adding.
fn draw_use_text(held: Option<&Data>) -> String {
    match held {
        Some(Data::Whole(use_of)) if *use_of == RegisterUse::ADD as i128 => {
            marks::MSG_REGISTER_ADDS.to_string()
        }
        Some(Data::Bool(true)) => marks::MSG_REGISTER_ADDS.to_string(),
        Some(Data::Whole(use_of)) if *use_of == RegisterUse::SUBTRACT as i128 => {
            marks::MSG_REGISTER_SUBTRACTS.to_string()
        }
        _ => marks::MSG_TOGGLE_OFF.to_string(),
    }
}

/// A chord's tensions in a cell: joined, closer where they would not fit, or counted where even then they would not.
fn tension_text(held: Option<&Data>) -> String {
    let Some(Data::List(tensions)) = held else {
        return marks::MSG_UNSET_MARK.to_string();
    };
    let texts: Vec<String> = tensions.iter().map(data_text).collect();
    for separator in [marks::MSG_TENSIONS_IN_CELL_SEPARATOR, ""] {
        if cell_width(&texts.join(separator)) <= CELL_TEXT_WIDTH {
            return texts.join(separator);
        }
    }
    named(
        marks::MSG_TENSIONS_COUNTED,
        &[(fill::COUNT, texts.len().into())],
    )
}

/// A value's cell on any other row: the row's default where it has bounds and is not quiet, a mark for none, a
/// Double's own mark, or the value as written.
fn value_text(name: &str, held: Option<&Data>) -> String {
    let description = described(name);
    match held {
        None if description.lowest.is_some() && !description.quiet => description
            .default
            .as_ref()
            .map_or("0".to_string(), plain_text),
        None => marks::MSG_UNSET_MARK.to_string(),
        Some(held) if name == Row::DOUBLE => {
            let text = data_text(held);
            marks::MSG_CELL_MARKS
                .iter()
                .find(|(row, _)| *row == name)
                .and_then(|(_, marks)| marks.iter().find(|(found, _)| *found == text))
                .map_or(text.clone(), |(_, mark)| mark.to_string())
        }
        Some(held) => data_text(held),
    }
}

/// What digits typed into a cell write: the edit the number they make writes, keeping the digits so far, or the cell
/// emptied where they make no number.
fn typed_into(digits: Typed, write: impl FnOnce(i64) -> RowEdit) -> RowEdit {
    let Some(number) = digits.number else {
        return RowEdit {
            typed: Some(String::new()),
            ..RowEdit::default()
        };
    };
    let mut edit = write(number);
    edit.typed = Some(digits.text);
    edit.continues = digits.continues;
    edit
}

/// A digit typed into a cell: the number it makes with the digits typed before, or the digit alone where that would be out
/// of range, or none where neither fits; extending the number continues the same edit, so that typing 12 is one undo step.
struct Typed {
    number: Option<i64>,
    text: String,
    continues: bool,
}

fn typed_number(typed: &str, digit: &str, lowest: i64, highest: i64) -> Typed {
    for text in [format!("{typed}{digit}"), digit.to_string()] {
        if let Ok(number) = text.parse::<i64>() {
            if (lowest..=highest).contains(&number) {
                let continues = !typed.is_empty() && text != digit;
                return Typed {
                    number: Some(number),
                    text,
                    continues,
                };
            }
        }
    }
    Typed {
        number: None,
        text: String::new(),
        continues: false,
    }
}

#[cfg(test)]
mod draw_use_tests {
    use super::*;

    /// A Use Draws row shows each step's use of its draw: + for adding, - for subtracting, off for neither, and + for an
    /// older file's true.
    #[test]
    fn a_use_draws_row_shows_what_each_step_does() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/draw_uses.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
        let song = setlist.get_song(spec::SONG).expect("the song");
        let pattern = setlist.get_pattern(spec::TUNE).expect("the pattern");
        let open = OpenHeadings::default();
        let middle_octave = 4;
        let rows = Rows {
            setlist: &setlist,
            song,
            pattern,
            name: spec::TUNE.to_string(),
            scale: Some(words::C_MAJOR.to_string()),
            open: &open,
            gauge_rows: 0,
            default_octave: middle_octave,
            keyswitch_slots: Vec::new(),
            slot_names: Vec::new(),
            keyswitch_hint: String::new(),
        };
        let row = DRAW_NOTE_ROWS[0].1;
        let steps_shown = 4;
        let shown: Vec<String> = (0..steps_shown)
            .map(|step| rows.cell_text(row, step))
            .collect();
        let expected = [
            marks::MSG_REGISTER_ADDS,
            marks::MSG_REGISTER_SUBTRACTS,
            marks::MSG_TOGGLE_OFF,
            marks::MSG_REGISTER_ADDS,
        ];
        assert_eq!(shown, expected);
    }
}

#[cfg(test)]
mod statement_asking_tests {
    use super::*;
    use crate::keybindings::StatementRow;

    /// The scenario: a pattern whose every step mutes when draw BD is below 2.
    fn mute_statements() -> Setlist {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/mute_statements.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        Setlist::read_text(&text).expect("the scenario's set is valid")
    }

    /// What ENTER on a row asks at the first step, through the rows the pattern editor shows.
    fn asked_on(setlist: &Setlist, row: &str) -> StatementAsking {
        let song = setlist.get_song(spec::SONG).expect("the song");
        let pattern = setlist.get_pattern(spec::TUNE).expect("the pattern");
        let open = OpenHeadings::default();
        let middle_octave = 4;
        let rows = Rows {
            setlist,
            song,
            pattern,
            name: spec::TUNE.to_string(),
            scale: Some(words::C_MAJOR.to_string()),
            open: &open,
            gauge_rows: 0,
            default_octave: middle_octave,
            keyswitch_slots: Vec::new(),
            slot_names: Vec::new(),
            keyswitch_hint: String::new(),
        };
        let item = KeyItem::of(&StatementRow::CLASS, &StatementRow::CHOOSE);
        let pressed = RowKey {
            item: &item,
            key: llamatron_names::keys::ENTER,
            typed: "",
        };
        let first_step = 0;
        let edit = rows.edit(row, first_step, &pressed);
        let Some(RowAsking::Statement(asking)) = edit.asking else {
            panic!("ENTER on {row} asks nothing");
        };
        asking
    }

    /// ENTER on the row of the draw tested opens a picker of no draw and every draw, on the one held, and the draw
    /// chosen there takes the statement's place while its operator and number stay.
    #[test]
    fn enter_on_the_draw_tested_picks_among_the_draws() {
        let setlist = mute_statements();
        let asking = asked_on(&setlist, Row::MUTE_C1);
        let mut expected = vec![marks::MSG_NONE_SHOWN.to_string()];
        expected.extend(DRAW_NAMES.iter().map(|name| name.to_string()));
        assert_eq!(asking.shown_choices(), expected);
        let held = DRAW_NAMES[1];
        assert_eq!(asking.shown_choices()[asking.current_place()], held);
        let chosen = DRAW_NAMES[0];
        let edit = asking.change.given(Some(Data::text(chosen)));
        let Some((_, Some(statement))) = edit.statement else {
            panic!("the choice gives no statement");
        };
        let part = |name: &str| statement.get(name).cloned();
        let below = "<";
        let number = 2;
        assert_eq!(
            part(file_format::StatementPart::REGISTER),
            Some(Data::text(chosen))
        );
        assert_eq!(
            part(file_format::StatementPart::OPERATOR),
            Some(Data::text(below))
        );
        assert_eq!(
            part(file_format::StatementPart::VALUE),
            Some(Data::whole(number))
        );
    }

    /// ENTER on the row of the statement's number asks for a number, showing the one held, and the number typed takes
    /// its place.
    #[test]
    fn enter_on_a_number_part_asks_for_the_number() {
        let setlist = mute_statements();
        let asking = asked_on(&setlist, Row::MUTE_C3);
        let held = 2;
        assert!(asking.choices.is_none());
        assert_eq!(asking.current_text(), held.to_string());
        let typed = 5;
        let edit = asking.change.given(Some(Data::whole(typed)));
        let Some((_, Some(statement))) = edit.statement else {
            panic!("the number gives no statement");
        };
        let value = statement.get(file_format::StatementPart::VALUE).cloned();
        assert_eq!(value, Some(Data::whole(typed)));
    }
}
