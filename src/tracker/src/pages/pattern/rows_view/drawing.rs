// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows view's drawing: each row's labels and each step's cell as text, and the grid's parts, rows and the
//! rules between them, handed to the step grid widget.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::file_format::{
    RegisterUse, Row, Section, TrackSetting, CC_ROWS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS,
    DRAW_VELOCITY_ROWS,
};
use llamatron_model::schema::tables::limits::MIN_DEGREE;
use llamatron_names::{characters, fill};
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{labels, marks, named};

use super::{data_text, described, plain_text, RowName, Rows, CELL_TEXT_WIDTH};
use crate::document::settings::{named_in, shown_octave};
use crate::document::uses::clip_slots_naming;
use crate::music::keyswitches::slot_of_row;
use crate::music::patterns::{self, value};
use crate::music::scales::scale_notes;
use crate::screen::text::cell_width;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::controls::vertical_gauge::VerticalGauge;
use crate::widgets::grids::pattern_grid::{LabelKind, RowLines, Rule, RuleKind, StepSpan};
use crate::widgets::grids::step_grid::{GridPart, StepGrid};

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

impl<'a> Rows<'a> {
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
                    .take(self.visible_row_count())
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                lines.push(label);
                lines
            }
            RowName::Row(name) if slot_of_row(name).is_some() => {
                let slot = slot_of_row(name).unwrap_or(0);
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
        for (song, _, _, track) in clip_slots_naming(self.setlist, Section::PATTERNS, &self.name) {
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

    pub fn cell_lines(&self, row: &RowName, step: usize) -> Vec<String> {
        let RowName::Row(name) = row else {
            return vec![String::new()];
        };
        if *name == Row::DEGREE && self.has_gauge() {
            let degree = self.shown_degree(step).unwrap_or(0);
            let mut lines = VerticalGauge::rising(degree, self.visible_row_count()).cells();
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

    pub(super) fn cell_text(&self, name: &str, step: usize) -> String {
        if let Some(slot) = slot_of_row(name) {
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
        let over = if degree > self.visible_row_count() as i64 {
            marks::MSG_OVER_THE_TOP_MARK
        } else {
            ""
        };
        format!("{degree}{over}")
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
