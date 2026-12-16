// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes the labels and cells of the rows view, and lays out its grid.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_drawing::pattern_grid::{
    LabelKind, PatternGridWidths, RowLines, RuledLine, RuledLineKind, StepSpan,
};
use llamatron_drawing::step_grid::{StepGrid, StepGridPart};
use llamatron_drawing::text::cell_width;
use llamatron_drawing::vertical_gauge::VerticalGauge;
use llamatron_drawing::LABEL_GAP;
use llamatron_model::file::constants::file_format::{
    DrawUse, PatternRowWords, SetSectionWords, CC_ROWS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS,
    DRAW_VELOCITY_ROWS,
};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::keyswitches::slot_of_row;
use llamatron_model::objects::pattern::notes::{self, value};
use llamatron_model::objects::pattern::rows::{row_label, MIN_DEGREE};
use llamatron_model::objects::scale::KIND;
use llamatron_model::objects::setlist::shown::shown_octave;
use llamatron_model::objects::setlist::uses::clip_slots_naming;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::values::scale::scale_notes;
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{fill, labels, marks};

use super::text::MSG_CELL_MARKS;
use super::{data_text, described, plain_text, RowName, RowsViewInputs, CELL_TEXT_WIDTH};
use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct RowsGridView<'a> {
    pub span: StepSpan<'a>,
    pub step: usize,
    pub label_width: usize,
    pub sounding: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Joints {
    Drawn,
    Hidden,
}

/// A section's heading, or its word for a section the view does not know.
fn section_name(section: &str) -> &str {
    RowSection::named(section).map_or(section, |known| known.shown_name())
}

fn scale_kind(setlist: &Setlist, name: &str) -> String {
    match setlist.named_scale(name) {
        Some(scale) => scale.get(&KIND),
        _ => String::new(),
    }
}

fn title_words(text: &str) -> String {
    as_title(&as_words(text))
}

fn draw_use_text(held: Option<&Data>) -> String {
    match held {
        Some(Data::Whole(use_of)) if *use_of == DrawUse::ADD as i128 => {
            marks::MSG_REGISTER_ADDS.to_string()
        }
        Some(Data::Bool(true)) => marks::MSG_REGISTER_ADDS.to_string(),
        Some(Data::Whole(use_of)) if *use_of == DrawUse::SUBTRACT as i128 => {
            marks::MSG_REGISTER_SUBTRACTS.to_string()
        }
        _ => marks::MSG_TOGGLE_OFF.to_string(),
    }
}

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
    named(marks::MSG_TENSIONS_COUNTED, &[(fill::COUNT, texts.len().into())])
}

fn value_text(name: &str, held: Option<&Data>) -> String {
    let description = described(name);
    match held {
        None if description.inherited => marks::MSG_INHERITED_CELL.to_string(),
        None if description.lowest.is_some() && !description.quiet => {
            description.default.as_ref().map_or("0".to_string(), plain_text)
        }
        None => marks::MSG_UNSET_MARK.to_string(),
        Some(held) if name == PatternRowWords::DOUBLE => {
            let text = data_text(held);
            MSG_CELL_MARKS
                .iter()
                .find(|(row, _)| *row == name)
                .and_then(|(_, marks)| marks.iter().find(|(found, _)| *found == text))
                .map_or(text.clone(), |(_, mark)| mark.to_string())
        }
        Some(held) => data_text(held),
    }
}

impl<'a> RowsViewInputs<'a> {
    pub(super) fn labels(&self, row: &RowName) -> Vec<String> {
        match row {
            RowName::Section(section) => {
                let mark = if self.is_open(section) {
                    marks::MSG_SECTION_OPEN_MARK
                } else {
                    marks::MSG_SECTION_CLOSED_MARK
                };
                vec![named(
                    labels::MSG_SECTION_LABEL,
                    &[(fill::MARK, mark.into()), (fill::NAME, section_name(section).into())],
                )]
            }
            RowName::Row(name) if *name == PatternRowWords::DEGREE => {
                let label = if self.is_drum() {
                    marks::MSG_DRUM_LETTER_ROW.to_string()
                } else {
                    row_label(name).to_string()
                };
                if !self.has_gauge() {
                    return vec![label];
                }
                let names: Vec<String> = match &self.scale {
                    None => (MIN_DEGREE..=self.full_rows() as i64)
                        .map(|degree| degree.to_string())
                        .collect(),
                    Some(scale) => {
                        let root = notes::scale_root(self.setlist, scale);
                        scale_notes(&root, &scale_kind(self.setlist, scale))
                            .split(' ')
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
            RowName::Row(name) => vec![row_label(name).to_string()],
        }
    }

    fn cc_label(&self, name: &str) -> String {
        let label = row_label(name).to_string();
        let lane = CC_ROWS.iter().position(|row| *row == name).unwrap_or(0);
        let mut plays: Vec<(String, TrackId)> = Vec::new();
        for (song, _, _, track) in
            clip_slots_naming(self.setlist, SetSectionWords::PATTERNS, &self.name)
        {
            if !plays.contains(&(song.clone(), track)) {
                plays.push((song, track));
            }
        }
        let mut numbers: Vec<Option<i64>> = Vec::new();
        for (song, track) in plays {
            let number = self
                .setlist
                .song(&song)
                .and_then(|song| song.track(track))
                .and_then(|held| held.get(&track::CC).get(lane).copied().flatten());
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
            &[(fill::LABEL, label.as_str().into()), (fill::NUMBER, number.as_str().into())],
        )
    }

    fn cell_lines(&self, row: &RowName, step: usize) -> Vec<String> {
        let RowName::Row(name) = row else {
            return vec![String::new()];
        };
        if *name == PatternRowWords::DEGREE && self.has_gauge() {
            let degree = self.shown_degree(step).unwrap_or(0);
            let mut lines = VerticalGauge::from_rows(degree, self.visible_row_count()).cells();
            lines.push(self.cell_text(name, step));
            return lines;
        }
        if self.blocked(name, step) {
            let mut lines = vec![String::new(); self.height(row) - 1];
            lines.push(marks::MSG_BLOCKED_CELL.to_string());
            return lines;
        }
        vec![self.cell_text(name, step)]
    }

    pub fn cell_text(&self, name: &str, step: usize) -> String {
        if let Some(slot) = slot_of_row(name) {
            if !self.is_note(step) && !self.applies_to_rests(name) {
                return String::new();
            }
            let on = self.slot_is_on(slot, step);
            return if on { marks::MSG_TOGGLE_ON } else { marks::MSG_TOGGLE_OFF }.to_string();
        }
        if let Some((kind, place)) = Self::statement_place(name) {
            return match self.statement(kind, step) {
                None => marks::MSG_UNSET_MARK.to_string(),
                Some(parts) => parts[place].map(data_text).unwrap_or_default(),
            };
        }
        let held = value(self.pattern, name, step);
        let note = self.is_note(step);
        match name {
            _ if name == PatternRowWords::DEGREE => self.degree_text(held, step),
            _ if name == PatternRowWords::OCTAVE => {
                if !note {
                    return String::new();
                }
                let octave =
                    held.and_then(Data::as_whole).map_or(self.default_octave, |whole| whole as i64);
                shown_octave(self.setlist, octave + self.octave_shift(step)).to_string()
            }
            _ if name == PatternRowWords::ACCIDENTAL
                || name == PatternRowWords::GATE
                || name == PatternRowWords::DOT
                || name == PatternRowWords::INVERSION =>
            {
                if !note {
                    return String::new();
                }
                held.map(data_text).unwrap_or_default()
            }
            _ if [
                PatternRowWords::ACCENT,
                PatternRowWords::GLIDE,
                PatternRowWords::TIE,
                PatternRowWords::GRAB,
                PatternRowWords::SLIDE,
                PatternRowWords::BASS_OCTAVE,
            ]
            .contains(&name)
                || DRAW_RESET_ROWS.iter().any(|(_, row)| *row == name) =>
            {
                if !note && !self.applies_to_rests(name) {
                    return String::new();
                }
                if held.is_some_and(Data::is_true) {
                    marks::MSG_TOGGLE_ON
                } else {
                    marks::MSG_TOGGLE_OFF
                }
                .to_string()
            }
            _ if DRAW_NOTE_ROWS.iter().chain(DRAW_VELOCITY_ROWS).any(|(_, row)| *row == name) => {
                draw_use_text(held)
            }
            _ if name == PatternRowWords::TENSION => tension_text(held),
            _ if name == PatternRowWords::CHORD_SCALE => held
                .map_or(marks::MSG_UNSET_MARK.to_string(), |kind| {
                    title_words(&data_text(kind)).chars().take(CELL_TEXT_WIDTH).collect()
                }),
            _ => {
                if !note && !self.applies_to_rests(name) {
                    return String::new();
                }
                value_text(name, held)
            }
        }
    }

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

    pub(crate) fn widest_label(&self) -> usize {
        self.every_row()
            .iter()
            .flat_map(|row| self.labels(row))
            .map(|label| cell_width(&label))
            .max()
            .unwrap_or(0)
            + LABEL_GAP
    }

    fn row_part(&self, row: &RowName, on_row: bool, view: &RowsGridView<'_>) -> StepGridPart {
        let RowsGridView { span: StepSpan { first, last, beats }, step, .. } = *view;
        let labels = self.labels(row);
        let cursor_line = labels.len() - 1;
        let kinds: Vec<LabelKind> = (0..labels.len())
            .map(|number| {
                if !(on_row && number == cursor_line) {
                    LabelKind::Plain
                } else if self.is_heading(row) {
                    LabelKind::Reversed
                } else {
                    LabelKind::Bold
                }
            })
            .collect();
        let node = if self.is_heading(row) {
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
                inherited: Vec::new(),
            }
        } else {
            RowLines {
                labels,
                label_kinds: kinds,
                heading: false,
                cells: (first..last).map(|each| self.cell_lines(row, each)).collect(),
                first,
                last,
                beats: beats.to_vec(),
                selected: on_row.then_some((step, cursor_line)),
                blocked: self.steps_where(row, (first, last), Self::blocked),
                inherited: self.steps_where(row, (first, last), Self::is_inherited),
            }
        };
        StepGridPart::Row(node)
    }

    /// The steps on screen, from the first to before the last, where a row's cells are drawn as a test of a step says;
    /// none on a section's heading.
    fn steps_where(
        &self,
        row: &RowName,
        (first, last): (usize, usize),
        test: fn(&Self, &str, usize) -> bool,
    ) -> Vec<usize> {
        match row {
            RowName::Row(name) => (first..last).filter(|step| test(self, name, *step)).collect(),
            RowName::Section(_) => Vec::new(),
        }
    }

    fn rule(&self, kind: RuledLineKind, joints: Joints, view: &RowsGridView<'_>) -> StepGridPart {
        let StepSpan { first, last, beats } = view.span;
        StepGridPart::Rule(RuledLine {
            kind,
            first,
            last,
            beats: beats.to_vec(),
            boxed: None,
            joints: joints == Joints::Drawn,
        })
    }

    fn rule_between(
        &self,
        above: Option<&RowName>,
        below: &RowName,
        view: &RowsGridView<'_>,
    ) -> StepGridPart {
        let heading_above = above.is_some_and(|row| self.is_heading(row));
        let heading_below = self.is_heading(below);
        if heading_above && heading_below {
            self.rule(RuledLineKind::Plain, Joints::Hidden, view)
        } else if heading_below {
            self.rule(RuledLineKind::Closing, Joints::Drawn, view)
        } else if heading_above {
            self.rule(RuledLineKind::Opening, Joints::Drawn, view)
        } else {
            self.rule(RuledLineKind::Inner, Joints::Drawn, view)
        }
    }

    pub(crate) fn grid(
        &self,
        rows: &[RowName],
        cursor: &RowName,
        view: &RowsGridView<'_>,
    ) -> StepGrid {
        StepGrid {
            parts: self.grid_parts(rows, cursor, view),
            first: view.span.first,
            last: view.span.last,
            beats: view.span.beats.to_vec(),
            sounding: view.sounding,
            widths: PatternGridWidths::with_label(view.label_width),
        }
    }

    fn grid_parts(
        &self,
        rows: &[RowName],
        cursor: &RowName,
        view: &RowsGridView<'_>,
    ) -> Vec<StepGridPart> {
        let mut parts =
            vec![self.rule(RuledLineKind::Top, Joints::Drawn, view), StepGridPart::StepNumbers];
        let mut all =
            vec![RowName::Row(PatternRowWords::DEGREE), RowName::Row(PatternRowWords::OCTAVE)];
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
        let joints = if blocks.last().is_some_and(|(row, _)| self.is_heading(row)) {
            Joints::Hidden
        } else {
            Joints::Drawn
        };
        parts.push(self.rule(RuledLineKind::Bottom, joints, view));
        parts
    }
}
