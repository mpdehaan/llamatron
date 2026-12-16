// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern's steps and piano roll.

use llamatron_drawing::geometry::Size;
use llamatron_drawing::map::{Map, PageImage};
use llamatron_drawing::pattern_grid::{
    self as grid, CellEdge, CellKind, LabelKind, RollCell, RollRow, RuledLine, RuledLineKind,
    CELL_WIDTH,
};
use llamatron_drawing::roll_grid::{RollGrid, RollPart, RollSpot};
use llamatron_drawing::step_grid::StepGrid;
use llamatron_drawing::text::Text;
use llamatron_math::constants::units::{HALVES, PAIR};
use llamatron_math::Rational;
use llamatron_model::constants::row_sections::KEYSWITCH_SECTION;
use llamatron_model::objects::pattern::notes::{note_span, partial_cell};
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_strings::marks;

use crate::pattern_page::constants::LINES_AROUND_ROWS;
use crate::pattern_page::cursor::{visible_step_count, PitchSpan};
use crate::pattern_page::describing::append_description;
use crate::pattern_page::header::PatternHeader;
use crate::pattern_page::rows::{RowName, RowsGridView, RowsViewInputs, PINNED_ROWS};
use crate::pattern_page::{PatternPage, PatternView, StepsLine};

#[derive(Clone, Copy)]
struct RollStep {
    pitch: i64,
    step: usize,
    cursor_step: Option<usize>,
    in_range: bool,
}

struct VisibleSteps {
    first: usize,
    last: usize,
    beats: Vec<usize>,
    cursor_pitch: i64,
}

/// Rounds to the nearest column, but never to none or to the whole cell.
fn filled_columns(part: Rational) -> usize {
    let twice = HALVES as i128;
    let columns = (part.numerator() * CELL_WIDTH as i128 * twice + part.denominator())
        .div_euclid(part.denominator() * twice);
    (columns as usize).clamp(1, CELL_WIDTH - 1)
}

/// A pattern's steps drawn with every row of every section, as a window shows them: the lines above the first
/// section, each section's lines under its heading, and the rule that closes the steps' box under the last.
pub struct StepsDrawing {
    pub above: Vec<Text>,
    pub sections: Vec<DrawnSection>,
    pub closing: Vec<Text>,
}

/// A section of a pattern's steps: which it is, its heading's line as drawn, the box's sides at either end, whether it is
/// open, and its lines.
pub struct DrawnSection {
    pub section: RowSection,
    pub heading: Text,
    pub is_open: bool,
    pub lines: Vec<Text>,
}

impl PatternPage<'_> {
    fn rule(&self, kind: RuledLineKind, window: &VisibleSteps, boxed: Option<usize>) -> RollPart {
        RollPart::Rule(RuledLine {
            kind,
            first: window.first,
            last: window.last,
            beats: window.beats.clone(),
            boxed,
            joints: true,
        })
    }

    fn pitch_row(&self, roll: &Roll<'_>, pitch: i64, window: &VisibleSteps) -> RollPart {
        let (first, last, beats) = (window.first, window.last, &window.beats);
        let on_row = pitch == window.cursor_pitch;
        let in_range = roll.in_range(pitch);
        let step = self.view.step;
        let label_kind = if on_row {
            LabelKind::Bold
        } else if in_range && roll.is_degree(pitch) {
            LabelKind::Plain
        } else {
            LabelKind::Dim
        };
        let cursor_step = on_row.then_some(step);
        let mut steps = Vec::new();
        for each in first..last {
            let at = RollStep { pitch, step: each, cursor_step, in_range };
            let (edge, cell) = step_cell(roll, &at);
            steps.push((each, edge, cell));
        }
        let last_edge = if on_row && (last == step || last == step + 1) {
            CellEdge::Cursor
        } else {
            CellEdge::Divider
        };
        RollPart::Pitch(RollRow {
            pitch,
            label: roll.row_label(pitch),
            label_kind,
            steps,
            beats: beats.to_vec(),
            last_edge,
        })
    }

    pub fn roll_body(&self, body: Size, sounding: Option<usize>) -> PageImage {
        let (mut lines, mut grid) = self.roll_drawn(body);
        grid.sounding = sounding;
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(&mut map));
        let roll = Roll::of(self.document.scope(), self.name);
        PageImage {
            lines: append_description(lines, &self.describe(&roll), body),
            map: map.below(above),
        }
    }

    /// The cell of the piano roll a window draws at a line and a column of its drawing, in the room it has; none where
    /// no cell is drawn there, such as a label or a rule.
    pub fn roll_spot(&self, body: Size, line: usize, column: usize) -> Option<RollSpot> {
        let (header, grid) = self.roll_drawn(body);
        grid.cell_at(line.checked_sub(header.len())?, column)
    }

    /// The header over the piano roll, and its grid in the room a window has, no step sounding.
    fn roll_drawn(&self, body: Size) -> (Vec<Text>, RollGrid) {
        let Size { width, height } = body;
        let roll = Roll::of(self.document.scope(), self.name);
        let rows = roll.rows();
        let pitch = self.view.cursor_pitch(&roll, &rows);
        let label_width = self.label_width(&roll);
        let count = roll.pattern.step_count() as usize;
        let (first, last) =
            self.view.window_of_steps(count, visible_step_count(width, label_width));
        let span =
            PitchSpan { rows: &rows, pitch, room: height.saturating_sub(LINES_AROUND_ROWS).max(1) };
        let pitches = self.view.roll.visible_pitches(&roll, &span);
        let beats = self.beats(roll.pattern);
        let step = self.view.step;
        let boxed_beside = |pitches: &[i64]| pitches.contains(&pitch).then_some(step);
        let header = PatternHeader {
            roll: &roll,
            width,
            steps: (first, last),
            extra: self.roll_extra(&roll),
        };
        let lines = self.header_lines(header);
        let window = VisibleSteps { first, last, beats: beats.clone(), cursor_pitch: pitch };
        let mut parts = vec![
            self.rule(RuledLineKind::Top, &window, None),
            RollPart::StepNumbers,
            self.rule(RuledLineKind::Heading, &window, boxed_beside(&pitches[..1])),
        ];
        for (place, each) in pitches.iter().enumerate() {
            parts.push(self.pitch_row(&roll, *each, &window));
            if roll.starts_an_octave(*each) && place + 1 < pitches.len() {
                let beside = boxed_beside(&pitches[place..place + PAIR]);
                parts.push(self.rule(RuledLineKind::Inner, &window, beside));
            }
        }
        let beside_last = boxed_beside(&pitches[pitches.len() - 1..]);
        parts.push(self.rule(RuledLineKind::Bottom, &window, beside_last));
        let keyswitched = (first..last).filter(|step| roll.switches_keys(*step)).collect();
        let sounding = None;
        (lines, RollGrid { parts, first, last, beats, sounding, keyswitched, label_width })
    }

    pub fn rows_body(&self, body: Size, sounding: Option<usize>) -> PageImage {
        let rows = self.rows();
        let shown = rows.visible_rows_from(body.height, self.view.rows.first_row);
        let (mut lines, mut grid) = self.steps_drawn(&rows, &shown, body.width);
        grid.sounding = sounding;
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(&mut map));
        let roll = Roll::of(self.document.scope(), self.name);
        PageImage {
            lines: append_description(lines, &self.describe(&roll), body),
            map: map.below(above),
        }
    }

    /// The steps with every row of every section, the Degree gauge whole, across a width, the step sounding where one
    /// is: the lines above the first section's heading, each section's lines below it, and the closing rule, which
    /// stands under the last section open or closed, its joints drawn only under rows.
    pub fn steps_sections(&self, width: usize, sounding: Option<usize>) -> StepsDrawing {
        let mut rows = self.rows();
        rows.gauge_rows = rows.full_rows();
        let every_row = rows.every_row();
        let (header, mut grid) = self.steps_drawn(&rows, &every_row[PINNED_ROWS..], width);
        grid.sounding = sounding;
        let is_last_open = rows.shown_sections().last().is_none_or(|word| rows.is_open(word));
        if !is_last_open {
            grid.hide_bottom_joints();
        }
        let mut lines = grid.draw(&mut Map::default());
        let closing = lines.pop().into_iter().collect();
        let starts = grid.heading_lines();
        let first = starts.first().copied().unwrap_or(lines.len());
        let mut above = header;
        above.extend_from_slice(&lines[..first]);
        let mut ends = starts.get(1..).unwrap_or_default().to_vec();
        ends.push(lines.len());
        let mut sections = Vec::new();
        let shown = rows.shown_sections();
        let named = shown.iter().filter_map(|word| Some((*word, RowSection::named(word)?)));
        for ((start, end), (word, section)) in starts.iter().zip(ends).zip(named) {
            let heading = lines[*start].clone();
            let lines = lines[start + 1..end].to_vec();
            sections.push(DrawnSection { section, heading, is_open: rows.is_open(word), lines });
        }
        StepsDrawing { above, sections, closing }
    }

    /// The view with the steps' cursor on the cell a window draws at a line of the steps, across a width, and a
    /// column; none where no cell is drawn there, such as a label or a rule.
    pub fn view_on_cell(
        &self,
        width: usize,
        line: StepsLine,
        column: usize,
    ) -> Option<PatternView> {
        let mut rows = self.rows();
        rows.gauge_rows = rows.full_rows();
        let every_row = rows.every_row();
        let (header, grid) = self.steps_drawn(&rows, &every_row[PINNED_ROWS..], width);
        let grid_line = match line {
            StepsLine::Above(line) => line.checked_sub(header.len())?,
            StepsLine::Section(section, line) => {
                let words = rows.shown_sections();
                let headings = words.iter().zip(grid.heading_lines());
                let mut found = headings.filter(|(word, _)| **word == section.word());
                found.next()?.1 + 1 + line
            }
        };
        let (row, step) = grid.cell_at(grid_line, column)?;
        let reachable = self.rows().reachable_rows();
        let at = reachable.iter().position(|each| Some(each) == every_row.get(row))?;
        let mut view = self.view.clone();
        view.go_to_row(at);
        view.go_to_step(step);
        Some(view)
    }

    /// The header over the steps, and the grid of the rows shown, across a width, no step sounding.
    fn steps_drawn(
        &self,
        rows: &RowsViewInputs<'_>,
        shown: &[RowName],
        width: usize,
    ) -> (Vec<Text>, StepGrid) {
        let roll = Roll::of(self.document.scope(), self.name);
        let label_width = self.label_width(&roll);
        let count = roll.pattern.step_count() as usize;
        let (first, last) =
            self.view.window_of_steps(count, visible_step_count(width, label_width));
        let (_, cursor) = self.view.row_cursor(rows);
        let section = rows.section_of(&cursor);
        let hint = match section {
            Some(section) if section == KEYSWITCH_SECTION => Some(rows.keyswitch_hint.clone()),
            _ => section.and_then(RowSection::named).and_then(RowSection::hint).map(str::to_string),
        };
        let extra = vec![hint.unwrap_or_else(|| self.scale_text(&roll))];
        let header = PatternHeader { roll: &roll, width, steps: (first, last), extra };
        let lines = self.header_lines(header);
        let beats = self.beats(roll.pattern);
        let view = RowsGridView {
            span: grid::StepSpan { first, last, beats: &beats },
            step: self.view.step,
            label_width: label_width.max(rows.widest_label()),
            sounding: None,
        };
        (lines, rows.grid(shown, &cursor, &view))
    }
}

fn step_cell(roll: &Roll<'_>, at: &RollStep) -> (CellEdge, RollCell) {
    let RollStep { pitch, step, cursor_step, in_range } = *at;
    let start = roll.covering.get(&step).copied();
    let pitch_of_start = start.and_then(|start| roll.pitch_of(start));
    let plain_edge = if cursor_step.is_some_and(|cursor| step == cursor || step == cursor + 1) {
        CellEdge::Cursor
    } else {
        CellEdge::Divider
    };
    let selected = cursor_step == Some(step);
    let note_here = start.is_some() && pitch_of_start == Some(pitch);
    let hollow = start.is_some_and(|start| roll.is_root_moved_or_omitted(start));
    let columns_of = |start: usize| {
        if step == start + note_span(roll.pattern, start, roll.step_size) - 1 {
            partial_cell(roll.pattern, start, roll.step_size).map_or(CELL_WIDTH, filled_columns)
        } else {
            CELL_WIDTH
        }
    };
    if !note_here {
        if let Some(start) = start.filter(|start| roll.ghost_pitches(*start).contains(&pitch)) {
            let edge = if start == step { plain_edge } else { CellEdge::Ghost };
            return (
                edge,
                RollCell {
                    kind: CellKind::Ghost,
                    mark: None,
                    hollow: false,
                    columns: columns_of(start),
                    selected,
                },
            );
        }
    }
    if let (true, Some(start)) = (note_here, start) {
        let edge = if start == step {
            plain_edge
        } else {
            if hollow {
                CellEdge::Hollow
            } else {
                CellEdge::Note
            }
        };
        let mark = if start != step {
            None
        } else if roll.grabs(start) {
            Some(marks::MSG_GRAB_NOTE_MARK.to_string())
        } else if roll.scale.is_none() {
            roll.accidental_symbol(start).map(str::to_string)
        } else {
            None
        };
        let columns = if step == start + note_span(roll.pattern, start, roll.step_size) - 1 {
            partial_cell(roll.pattern, start, roll.step_size).map_or(CELL_WIDTH, filled_columns)
        } else {
            CELL_WIDTH
        };
        return (edge, RollCell { kind: CellKind::Note, mark, hollow, columns, selected });
    }
    let kind = if selected || in_range { CellKind::Empty } else { CellKind::OutOfRange };
    (plain_edge, RollCell::of(kind, selected))
}
