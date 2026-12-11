// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the pattern editor's rows view and piano roll.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::{HALVES, PAIR};
use llamatron_math::Rational;
use llamatron_model::objects::pattern::{Pattern, TIME_SIGNATURE};

use super::cursor::PitchSpan;
use super::roll::Roll;
use super::roll_edits::switches_keys;
use super::{PatternEditor, LINES_AROUND_ROWS};
use crate::constants::pages;
use crate::music::patterns::{note_span, partial_cell};
use crate::page_core::page::PageImage;
use crate::pages::listening::sounding_step;
use crate::pages::pattern::pattern_editor::header::PatternEditorHeader;
use crate::pages::pattern::rows_view::sections::RowSection;
use crate::pages::pattern::rows_view::RowsGridView;
use crate::prelude::*;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::geometry::Size;
use crate::widgets::grids::pattern_grid::{
    self as grid, CellEdge, CellKind, LabelKind, RollCell, RollRow, RuledLine, RuledLineKind,
    CELL_WIDTH,
};
use crate::widgets::grids::roll_grid::{RollGrid, RollPart};
use crate::widgets::map::Map;
use crate::widgets::Widget;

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

pub(super) fn fraction(length: Rational) -> String {
    if length.denominator() == 1 {
        length.numerator().to_string()
    } else {
        format!("{}/{}", length.numerator(), length.denominator())
    }
}

impl PatternEditor {
    pub(super) fn label_width(&self, app: &App, roll: &Roll<'_>) -> usize {
        let rows_width = self.rows(app).widest_label();
        if roll.pattern.is_drum() {
            return rows_width;
        }
        rows_width.max(roll.widest_row_label() + LABEL_GAP)
    }

    pub(super) fn beats(&self, app: &App, pattern: &Pattern) -> Vec<usize> {
        let signature = pattern
            .own(&TIME_SIGNATURE)
            .unwrap_or_else(|| app.document.song().get(&TIME_SIGNATURE));
        let step_size = app.document.setlist().pattern_step_size(pattern);
        (0..pattern.step_count() as usize)
            .filter(|step| signature.starts_a_beat(step_size * Rational::whole(*step as i128)))
            .collect()
    }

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
        let step = self.step;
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
            let (edge, cell) = Self::step_cell(roll, &at);
            steps.push((each, edge, cell));
        }
        let last_edge = if on_row && (last == step || last == step + 1) {
            CellEdge::Cursor
        } else {
            CellEdge::Divider
        };
        RollPart::Pitch(RollRow {
            label: roll.row_label(pitch),
            label_kind,
            steps,
            beats: beats.to_vec(),
            last_edge,
        })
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

    pub(super) fn roll_body(&self, app: &App, width: usize, height: usize) -> PageImage {
        let roll = Roll::of(app, &self.name);
        let rows = roll.rows();
        let pitch = self.cursor_pitch(&roll, &rows);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.step_count() as usize;
        let (first, last) =
            self.window_of_steps(count, self.visible_step_count(width, label_width));
        let span =
            PitchSpan { rows: &rows, pitch, room: height.saturating_sub(LINES_AROUND_ROWS).max(1) };
        let pitches = self.roll.visible_pitches(&roll, &span);
        let beats = self.beats(app, roll.pattern);
        let boxed_beside = |pitches: &[i64]| pitches.contains(&pitch).then_some(self.step);
        let header = PatternEditorHeader {
            roll: &roll,
            width,
            steps: (first, last),
            extra: self.roll_extra(app, &roll),
        };
        let mut lines = self.header_lines(app, header);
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
        let keyswitched = (first..last).filter(|step| switches_keys(&roll, *step)).collect();
        let grid = RollGrid {
            parts,
            first,
            last,
            beats,
            sounding: sounding_step(app, &self.name),
            keyswitched,
            label_width,
        };
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(width, &mut map));
        PageImage {
            lines: Self::append_description(
                lines,
                &self.describe(app, &roll),
                Size { width, height },
            ),
            map: map.below(above),
        }
    }

    pub(super) fn rows_body(&self, app: &App, width: usize, height: usize) -> PageImage {
        let roll = Roll::of(app, &self.name);
        let rows = self.rows(app);
        let label_width = self.label_width(app, &roll);
        let count = roll.pattern.step_count() as usize;
        let (first, last) =
            self.window_of_steps(count, self.visible_step_count(width, label_width));
        let (_, cursor) = self.row_cursor(&rows);
        let shown = rows.visible_rows_from(height, self.rows.first_row);
        let section = rows.section_of(&cursor);
        let hint = match section {
            Some(section) if section == pages::KEYSWITCH_SECTION => {
                Some(rows.keyswitch_hint.clone())
            }
            _ => section.and_then(RowSection::named).and_then(RowSection::hint).map(str::to_string),
        };
        let extra = vec![hint.unwrap_or_else(|| self.scale_text(app, &roll))];
        let header = PatternEditorHeader { roll: &roll, width, steps: (first, last), extra };
        let mut lines = self.header_lines(app, header);
        let beats = self.beats(app, roll.pattern);
        let label_width = self.label_width(app, &roll).max(rows.widest_label());
        let sounding = sounding_step(app, &self.name);
        let view = RowsGridView {
            span: grid::StepSpan { first, last, beats: &beats },
            step: self.step,
            label_width,
            sounding,
        };
        let grid = rows.grid(&shown, &cursor, &view);
        let above = lines.len();
        let mut map = Map::default();
        lines.extend(grid.draw(width, &mut map));
        PageImage {
            lines: Self::append_description(
                lines,
                &self.describe(app, &roll),
                Size { width, height },
            ),
            map: map.below(above),
        }
    }
}
