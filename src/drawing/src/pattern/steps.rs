// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern's steps: each row's label lines and cells, the Degree gauge whole, the grid of rows and rules under
//! its header, cut into its sections; and finds the row and step under a character.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::rows::MIN_DEGREE;
use llamatron_model::pages::pattern_header::PatternHeaderCells;
use llamatron_model::pages::pattern_rows::{
    data_text, section_of, PatternRows, RowName, PINNED_ROWS,
};
use llamatron_model::pages::row_sections::RowSection;
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{fill, marks, named};

use crate::map::Map;
use crate::pattern::header::header_lines;
use crate::pattern::scroll::visible_step_count;
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{
    LabelKind, PatternGridWidths, RowLines, RuledLine, RuledLineKind, StepSpan,
};
use crate::step_grid::{StepGrid, StepGridPart};
use crate::text::{cell_width, Text};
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

fn rule(kind: RuledLineKind, joints: Joints, view: &RowsGridView<'_>) -> StepGridPart {
    let StepSpan { first, last, beats } = view.span;
    StepGridPart::Rule(RuledLine {
        kind,
        first,
        last,
        beats: beats.clone(),
        boxed: None,
        joints: joints == Joints::Drawn,
    })
}

/// The rule between a row and the row below it: plain between two headings, closing a box above a heading, opening one
/// under a heading, else inner.
fn rule_between(above: Option<&RowName>, below: &RowName, view: &RowsGridView<'_>) -> StepGridPart {
    let heading_above = above.is_some_and(is_heading);
    let heading_below = is_heading(below);
    if heading_above && heading_below {
        rule(RuledLineKind::Plain, Joints::Hidden, view)
    } else if heading_below {
        rule(RuledLineKind::Closing, Joints::Drawn, view)
    } else if heading_above {
        rule(RuledLineKind::Opening, Joints::Drawn, view)
    } else {
        rule(RuledLineKind::Inner, Joints::Drawn, view)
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
            beats: BeatSteps::default(),
            selected: None,
            blocked: Vec::new(),
            inherited: Vec::new(),
        };
        if !is_heading(row) {
            lines.heading = false;
            lines.cells = (first..last).map(|each| self.cell_lines(row, each)).collect();
            lines.beats = beats.clone();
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

    /// The grid of the pinned rows and the rows shown under them, the cursor on a row.
    pub fn grid(&self, rows: &[RowName], cursor: &RowName, view: &RowsGridView<'_>) -> StepGrid {
        StepGrid {
            parts: self.grid_parts(rows, cursor, view),
            first: view.span.first,
            last: view.span.last,
            beats: view.span.beats.clone(),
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
            vec![rule(RuledLineKind::Top, Joints::Drawn, view), StepGridPart::StepNumbers];
        let mut all =
            vec![RowName::Row(PatternRowWords::DEGREE), RowName::Row(PatternRowWords::OCTAVE)];
        all.extend(rows.iter().cloned());
        let blocks = self.row_blocks(&all);
        for (number, (row, rule_before)) in blocks.iter().enumerate() {
            if *rule_before {
                let above = number.checked_sub(1).map(|before| &blocks[before].0);
                parts.push(rule_between(above, row, view));
            }
            parts.push(self.row_part(row, row == cursor, view));
            if self.rule_after(row) && number + 1 < blocks.len() {
                parts.push(rule_between(Some(row), &blocks[number + 1].0, view));
            }
        }
        let joints = if blocks.last().is_some_and(|(row, _)| is_heading(row)) {
            Joints::Hidden
        } else {
            Joints::Drawn
        };
        parts.push(rule(RuledLineKind::Bottom, joints, view));
        parts
    }
}

/// A line of a pattern's steps as a window draws them: a line above the first section's heading, counted from the top,
/// or a line of a section, counted from the first under its heading.
#[derive(Clone, Copy)]
pub enum StepsLine {
    Above(usize),
    Section(RowSection, usize),
}

/// A pattern's steps drawn with every row of every section, as a window shows them: the lines above the first
/// section, each section's lines under its heading, and the rule that closes the steps' box under the last.
pub struct StepsDrawing {
    pub above: Vec<Text>,
    pub sections: Vec<DrawnSection>,
    pub closing: Vec<Text>,
}

/// A section of a pattern's steps: which it is, its heading's line as drawn, whether it is open, and its lines.
pub struct DrawnSection {
    pub section: RowSection,
    pub heading: Text,
    pub is_open: bool,
    pub lines: Vec<Text>,
}

impl PatternDrawing<'_> {
    /// The steps with every row of every section, the Degree gauge whole, across a width, the step sounding where one
    /// is: the lines above the first section's heading, each section's lines below it, and the closing rule, which
    /// stands under the last section open or closed, its joints drawn only under rows.
    pub fn steps_sections(&self, width: usize, sounding: Option<usize>) -> StepsDrawing {
        let rows = self.rows();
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
        let shown = rows.shown_sections();
        let named = shown.iter().filter_map(|word| Some((*word, RowSection::named(word)?)));
        let sections = starts
            .iter()
            .zip(ends)
            .zip(named)
            .map(|((start, end), (word, section))| DrawnSection {
                section,
                heading: lines[*start].clone(),
                is_open: rows.is_open(word),
                lines: lines[start + 1..end].to_vec(),
            })
            .collect();
        StepsDrawing { above, sections, closing }
    }

    /// The place among the rows reachable and the step of the cell a window draws at a line of the steps, across a
    /// width, and a column; none where no cell is drawn there, such as a label or a rule.
    pub fn view_on_cell(
        &self,
        width: usize,
        line: StepsLine,
        column: usize,
    ) -> Option<(usize, usize)> {
        let rows = self.rows();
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
        let reachable = rows.reachable_rows();
        let place = reachable.iter().position(|each| Some(each) == every_row.get(row))?;
        Some((place, step))
    }

    /// The degree the Degree gauge stands for on a line a window draws above the steps' sections, across a width; none
    /// off the gauge's lines, or on a pattern with no gauge.
    pub fn degree_on_line(&self, width: usize, line: usize) -> Option<i64> {
        let (level, gauge) = self.gauge_level(width, line)?;
        (MIN_DEGREE..=gauge).contains(&level).then_some(level)
    }

    /// The degree of the Degree gauge a drag stands at on a line above the steps' sections, across a width, a line
    /// above its top standing at the top and one below its bottom at the bottom, as a drag past either end holds
    /// there; none on a pattern with no gauge.
    pub fn degree_toward(&self, width: usize, line: usize) -> Option<i64> {
        let (level, gauge) = self.gauge_level(width, line)?;
        Some(level.clamp(MIN_DEGREE, gauge))
    }

    /// The level of the Degree gauge a line above the steps' sections stands at, across a width, its bottom line the
    /// first degree, with the gauge's count of lines; none on a pattern with no gauge.
    fn gauge_level(&self, width: usize, line: usize) -> Option<(i64, i64)> {
        let rows = self.rows();
        if !rows.has_gauge() {
            return None;
        }
        let every_row = rows.every_row();
        let (header, grid) = self.steps_drawn(&rows, &every_row[PINNED_ROWS..], width);
        // The Degree row is the grid's first.
        let top = header.len() + grid.row_top(0)?;
        let gauge = i64::try_from(rows.gauge_rows()).ok()?;
        let from_top = i64::try_from(line).ok()? - i64::try_from(top).ok()?;
        // The gauge's lines stand for the degrees from its count down to the first (VerticalGauge::from_rows).
        Some((gauge - from_top, gauge))
    }

    /// The header over the steps, and the grid of the rows shown, across a width, no step sounding: the header ends in
    /// the hint of the cursor's section where it has one, else the pattern's scale.
    fn steps_drawn(
        &self,
        rows: &PatternRows<'_>,
        shown: &[RowName],
        width: usize,
    ) -> (Vec<Text>, StepGrid) {
        let roll = self.roll();
        let label_width = self.label_width(&roll);
        let count = roll.pattern.step_count() as usize;
        let (first, last) = self.shown_steps(count, visible_step_count(width, label_width));
        let (_, cursor) = rows.reachable_row(self.cursor.row);
        let section = section_of(&cursor);
        let hint = match section {
            Some(RowSection::Keyswitch) => Some(rows.keyswitch_hint().to_string()),
            _ => section.and_then(RowSection::hint).map(str::to_string),
        };
        let cells = PatternHeaderCells::new(self.scope, self.name);
        let extra = vec![hint.unwrap_or_else(|| cells.scale_text())];
        let lines = header_lines(&cells, width, (first, last), extra);
        let beats = BeatSteps::of(roll.pattern, self.scope);
        let grid = StepsGrid { rows };
        let view = RowsGridView {
            span: StepSpan { first, last, beats: &beats },
            step: self.cursor.step,
            label_width: label_width.max(grid.widest_label()),
            sounding: None,
        };
        (lines, grid.grid(shown, &cursor, &view))
    }
}
