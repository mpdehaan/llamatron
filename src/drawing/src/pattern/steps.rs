// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern's steps: each row's label lines and cells, the Degree gauge whole, and the grid of rows and rules.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::pages::pattern_rows::{data_text, PatternRows, RowName};
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{fill, marks, named};

use crate::pattern_grid::{
    LabelKind, PatternGridWidths, RowLines, RuledLine, RuledLineKind, StepSpan,
};
use crate::step_grid::{StepGrid, StepGridPart};
use crate::text::cell_width;
use crate::vertical_gauge::VerticalGauge;
use crate::LABEL_GAP;

/// The characters a cell's text takes, inside its borders.
pub const CELL_TEXT_WIDTH: usize = 5;

/// The steps on screen, the step under the cursor, the width of the labels and the step sounding where one is.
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

/// The rows of a pattern drawn as the steps' grid.
pub struct StepsGrid<'a> {
    pub rows: &'a PatternRows<'a>,
}

fn is_heading(row: &RowName) -> bool {
    matches!(row, RowName::Section(_))
}

/// How a line of a row's label is drawn: the cursor's line bold, or reversed on a heading; else plain.
fn label_kind(row: &RowName, is_cursor: bool) -> LabelKind {
    match (is_cursor, is_heading(row)) {
        (false, _) => LabelKind::Plain,
        (true, true) => LabelKind::Reversed,
        (true, false) => LabelKind::Bold,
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

impl StepsGrid<'_> {
    /// A row's lines of labels: the Degree gauge's names from the top, over the Degree row's label; else its one label.
    pub fn labels(&self, row: &RowName) -> Vec<String> {
        let label = self.rows.label(row);
        if *row != RowName::Row(PatternRowWords::DEGREE) || !self.rows.has_gauge() {
            return vec![label];
        }
        let mut lines: Vec<String> = self.rows.degree_names().into_iter().rev().collect();
        lines.push(label);
        lines
    }

    fn height(&self, row: &RowName) -> usize {
        self.labels(row).len()
    }

    fn rule_after(&self, row: &RowName) -> bool {
        match row {
            RowName::Section(_) => true,
            RowName::Row(name) => {
                *name == PatternRowWords::OCTAVE
                    || (*name == PatternRowWords::DEGREE && self.rows.has_gauge())
            }
        }
    }

    /// Each row with whether a rule stands above it: before a heading, unless a rule already stands under the row above.
    fn row_blocks(&self, rows: &[RowName]) -> Vec<(RowName, bool)> {
        let mut blocks = Vec::new();
        let mut after_rule = false;
        for row in rows {
            blocks.push((row.clone(), is_heading(row) && !after_rule));
            after_rule = self.rule_after(row);
        }
        blocks
    }

    fn cell_lines(&self, row: &RowName, step: usize) -> Vec<String> {
        let RowName::Row(name) = row else {
            return vec![String::new()];
        };
        if *name == PatternRowWords::DEGREE && self.rows.has_gauge() {
            let degree = self.rows.shown_degree(step).unwrap_or(0);
            let mut lines = VerticalGauge::from_rows(degree, self.rows.gauge_rows()).cells();
            lines.push(self.cell_text(name, step));
            return lines;
        }
        if self.rows.blocked(name, step) {
            let mut lines = vec![String::new(); self.height(row) - 1];
            lines.push(marks::MSG_BLOCKED_CELL.to_string());
            return lines;
        }
        vec![self.cell_text(name, step)]
    }

    /// The text of a step's cell on a row, in the room a cell has.
    pub fn cell_text(&self, name: &str, step: usize) -> String {
        let held = || value(self.rows.pattern(), name, step);
        if name == PatternRowWords::TENSION {
            return tension_text(held());
        }
        if name == PatternRowWords::CHORD_SCALE {
            return held().map_or(marks::MSG_UNSET_MARK.to_string(), |kind| {
                as_title(&as_words(&data_text(kind))).chars().take(CELL_TEXT_WIDTH).collect()
            });
        }
        self.rows.shown_value(name, step)
    }

    /// The width of the widest label of every row, with the gap after it.
    pub fn widest_label(&self) -> usize {
        self.rows
            .every_row()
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
        let label_kinds = (0..labels.len())
            .map(|number| label_kind(row, on_row && number == cursor_line))
            .collect();
        let mut lines = RowLines {
            labels,
            label_kinds,
            heading: true,
            cells: Vec::new(),
            first,
            last,
            beats: Vec::new(),
            selected: None,
            blocked: Vec::new(),
            inherited: Vec::new(),
        };
        if !is_heading(row) {
            lines.heading = false;
            lines.cells = (first..last).map(|each| self.cell_lines(row, each)).collect();
            lines.beats = beats.to_vec();
            lines.selected = on_row.then_some((step, cursor_line));
            lines.blocked =
                self.steps_where(row, (first, last), |rows, name, step| rows.blocked(name, step));
            lines.inherited = self
                .steps_where(row, (first, last), |rows, name, step| rows.is_inherited(name, step));
        }
        StepGridPart::Row(lines)
    }

    /// The steps on screen, from the first to before the last, where a row's cells are drawn as a test of a step says;
    /// none on a section's heading.
    fn steps_where(
        &self,
        row: &RowName,
        (first, last): (usize, usize),
        test: fn(&PatternRows<'_>, &str, usize) -> bool,
    ) -> Vec<usize> {
        match row {
            RowName::Row(name) => {
                (first..last).filter(|step| test(self.rows, name, *step)).collect()
            }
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
        let heading_above = above.is_some_and(is_heading);
        let heading_below = is_heading(below);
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

    /// The grid of the pinned rows and the rows shown under them, the cursor on a row.
    pub fn grid(&self, rows: &[RowName], cursor: &RowName, view: &RowsGridView<'_>) -> StepGrid {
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
        let joints = if blocks.last().is_some_and(|(row, _)| is_heading(row)) {
            Joints::Hidden
        } else {
            Joints::Drawn
        };
        parts.push(self.rule(RuledLineKind::Bottom, joints, view));
        parts
    }
}
