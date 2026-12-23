// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a pattern's steps: each row's label lines and cells, the Degree gauge whole, the grid of rows and rules under
//! the line of its steps on screen, cut into its sections; and finds the row and step under a character.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::rows::MIN_DEGREE;
use llamatron_model::pages::pattern_rows::{data_text, PatternRows, RowName, PINNED_ROWS};
use llamatron_model::pages::row_sections::RowSection;
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{fill, marks, named};

use crate::drawn::Drawing;
use crate::map::Map;
use crate::pattern::header::{places_line, steps_shown_text};
use crate::pattern::PatternDrawing;
use crate::pattern_grid::{LabelKind, PatternGridWidths, RowLines, RuledLineKind, StepSpan};
use crate::step_grid::{StepGrid, StepGridPart, GAUGE_RULE_LINES};
use crate::text::{cell_width, Text};
use crate::vertical_gauge::{GaugeFill, VerticalGauge};
use crate::LABEL_GAP;

/// The characters a cell's text takes, inside its borders.
pub const CELL_TEXT_WIDTH: usize = 5;

/// The steps on screen, the row and the step under the cursor and the width of the labels.
#[derive(Clone, Copy)]
pub struct RowsGridView<'a> {
    pub span: StepSpan<'a>,
    pub row: &'a RowName,
    pub step: usize,
    pub label_width: usize,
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
    /// A row's lines of labels: the Degree gauge's names from the top, then the line of the rule under the gauge, over
    /// the Degree row's label; else its one label.
    pub fn labels(&self, row: &RowName) -> Vec<String> {
        let label = self.rows.label(row);
        if *row != RowName::Row(PatternRowWords::DEGREE) || !self.rows.has_gauge() {
            return vec![label];
        }
        let mut lines: Vec<String> = self.rows.degree_names().into_iter().rev().collect();
        lines.extend(vec![String::new(); GAUGE_RULE_LINES]);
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

    /// How much of each line of the Degree gauge, from the top, a step's bar fills; none on any other row, or on a
    /// pattern with no gauge.
    fn gauge_fills(&self, row: &RowName, step: usize) -> Option<Vec<GaugeFill>> {
        let is_gauge = *row == RowName::Row(PatternRowWords::DEGREE) && self.rows.has_gauge();
        let degree = self.rows.shown_degree(step).unwrap_or(0);
        is_gauge.then(|| VerticalGauge::from_rows(degree, self.rows.gauge_rows()).fills())
    }

    fn cell_lines(&self, row: &RowName, step: usize) -> Vec<String> {
        let RowName::Row(name) = row else {
            return vec![String::new()];
        };
        if *name == PatternRowWords::DEGREE && self.rows.has_gauge() {
            let mut lines = vec![String::new(); self.rows.gauge_rows() + GAUGE_RULE_LINES];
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

    /// A row's lines as they stand in the grid, its labels and whether it is a section's heading, its cells left out.
    fn row_outline(&self, row: &RowName, on_row: bool, view: &RowsGridView<'_>) -> RowLines {
        let RowsGridView { span: StepSpan { first, last, .. }, .. } = *view;
        let labels = self.labels(row);
        let cursor_line = labels.len() - 1;
        let label_kinds = (0..labels.len())
            .map(|number| label_kind(row, on_row && number == cursor_line))
            .collect();
        RowLines {
            labels,
            label_kinds,
            heading: is_heading(row),
            cells: Vec::new(),
            first,
            last,
            selected: None,
            blocked: Vec::new(),
            inherited: Vec::new(),
            gauge: Vec::new(),
            filled: Vec::new(),
        }
    }

    /// A row's part of the grid with its outline's lines, which stand where the drawn row's do, and nothing more.
    fn outline_part(&self, row: &RowName, on_row: bool, view: &RowsGridView<'_>) -> StepGridPart {
        StepGridPart::Row(Box::new(self.row_outline(row, on_row, view)))
    }

    /// A row's part of the grid as drawn: its outline, and a row that is no heading its cells on every step shown.
    fn row_part(&self, row: &RowName, on_row: bool, view: &RowsGridView<'_>) -> StepGridPart {
        let RowsGridView { span: StepSpan { first, last, .. }, .. } = *view;
        let mut lines = self.row_outline(row, on_row, view);
        let cursor_line = lines.labels.len() - 1;
        if !lines.heading {
            lines.cells = (first..last).map(|each| self.cell_lines(row, each)).collect();
            lines.selected = on_row.then_some(cursor_line);
            lines.blocked =
                self.steps_where(row, (first, last), |rows, name, step| rows.blocked(name, step));
            lines.inherited = self
                .steps_where(row, (first, last), |rows, name, step| rows.is_inherited(name, step));
            lines.gauge = (first..last).filter_map(|each| self.gauge_fills(row, each)).collect();
        }
        StepGridPart::Row(Box::new(lines))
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

    /// The grid of the pinned rows and the rows shown under them, the cursor on the view's row.
    pub fn grid(&self, rows: &[RowName], view: &RowsGridView<'_>) -> StepGrid {
        self.laid_grid(view, self.grid_parts(rows, view, Self::row_part))
    }

    /// The grid of the pinned rows and the rows shown under them laid out as drawn, each row's cells left out: where
    /// each row and step stands, for finding what is drawn at a place.
    fn outline(&self, rows: &[RowName], view: &RowsGridView<'_>) -> StepGrid {
        self.laid_grid(view, self.grid_parts(rows, view, Self::outline_part))
    }

    /// A grid of parts across the steps a view shows.
    fn laid_grid(&self, view: &RowsGridView<'_>, parts: Vec<StepGridPart>) -> StepGrid {
        StepGrid {
            parts,
            first: view.span.first,
            last: view.span.last,
            cursor_step: view.step,
            beats: view.span.beats.clone(),
            widths: PatternGridWidths::with_label(view.label_width),
        }
    }

    /// The grid's parts from its head to its bottom rule, each row's part made by a function of the row, whether the
    /// cursor is on it, and the view.
    fn grid_parts(
        &self,
        rows: &[RowName],
        view: &RowsGridView<'_>,
        part: fn(&Self, &RowName, bool, &RowsGridView<'_>) -> StepGridPart,
    ) -> Vec<StepGridPart> {
        let mut parts = StepGridPart::head();
        let mut all =
            vec![RowName::Row(PatternRowWords::DEGREE), RowName::Row(PatternRowWords::OCTAVE)];
        all.extend(rows.iter().cloned());
        let blocks = self.row_blocks(&all);
        for (number, (row, rule_before)) in blocks.iter().enumerate() {
            if *rule_before {
                parts.push(StepGridPart::Rule(RuledLineKind::Inner));
            }
            parts.push(part(self, row, row == view.row, view));
            if self.rule_after(row) && number + 1 < blocks.len() {
                parts.push(StepGridPart::Rule(RuledLineKind::Inner));
            }
        }
        parts.push(StepGridPart::Rule(RuledLineKind::Bottom));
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

/// A pattern's steps drawn with every row of every section, as a window shows them: the drawing above the first
/// section, each section's drawing under its heading, and, under a last section that is closed, the drawing of the
/// rule that closes the steps' box, which an open last section's drawing ends with.
pub struct StepsDrawing {
    pub above: Drawing,
    pub sections: Vec<DrawnSection>,
    pub closing: Option<Drawing>,
}

/// A section of a pattern's steps: which it is, its heading's line as drawn, whether it is open, and its drawing.
pub struct DrawnSection {
    pub section: RowSection,
    pub heading: Text,
    pub is_open: bool,
    pub drawing: Drawing,
}

impl PatternDrawing<'_> {
    /// The steps with every row of every section, the Degree gauge whole, across a width, cut before each section's
    /// heading: the drawing above the first heading, each section's drawing below it, and the rule closing the steps'
    /// box, ending the last section's drawing where it is open and else apart.
    pub fn steps_sections(&self, width: usize) -> StepsDrawing {
        let rows = self.rows();
        let (header, mut grid) =
            self.steps_drawn(&rows, width, |grid, shown, view| grid.grid(shown, view));
        let mut parts = std::mem::take(&mut grid.parts);
        let closing: Vec<StepGridPart> = parts.pop().into_iter().collect();
        let mut above = Vec::new();
        let mut groups: Vec<Vec<StepGridPart>> = Vec::new();
        for part in parts {
            if part.is_heading() {
                groups.push(Vec::new());
            }
            groups.last_mut().unwrap_or(&mut above).push(part);
        }
        let is_last_open = rows.shown_sections().last().is_none_or(|word| rows.is_open(word));
        let closing = if is_last_open {
            groups.last_mut().unwrap_or(&mut above).extend(closing);
            None
        } else {
            Some(grid.with_parts(closing).drawing(&[], &mut Map::default()))
        };
        let above = grid.with_parts(above).drawing(&header, &mut Map::default());
        let shown = rows.shown_sections();
        let named = shown.iter().filter_map(|word| Some((*word, RowSection::named(word)?)));
        let sections = groups
            .into_iter()
            .zip(named)
            .map(|(mut group, (word, section))| {
                let heading = grid.with_parts(vec![group.remove(0)]).draw(&mut Map::default());
                DrawnSection {
                    section,
                    heading: heading.into_iter().next().unwrap_or_default(),
                    is_open: rows.is_open(word),
                    drawing: grid.with_parts(group).drawing(&[], &mut Map::default()),
                }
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
        let (header, grid) = self.steps_outline(&rows, width);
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
        let (header, grid) = self.steps_outline(&rows, width);
        // The Degree row is the grid's first.
        let top = header.len() + grid.row_top(0)?;
        let gauge = i64::try_from(rows.gauge_rows()).ok()?;
        let from_top = i64::try_from(line).ok()? - i64::try_from(top).ok()?;
        // The gauge's lines stand for the degrees from its count down to the first (VerticalGauge::from_rows).
        Some((gauge - from_top, gauge))
    }

    /// The line of the steps on screen over the steps, and the outline of the grid of every row, across a width: where
    /// each row and step stands as drawn, no cell drawn.
    fn steps_outline(&self, rows: &PatternRows<'_>, width: usize) -> (Vec<Text>, StepGrid) {
        self.steps_drawn(rows, width, |grid, shown, view| grid.outline(shown, view))
    }

    /// The line of the steps on screen over the steps, and the grid of every row under the pinned rows, across a
    /// width, laid out by a function of the steps' grid: drawn whole, or its outline alone.
    fn steps_drawn(
        &self,
        rows: &PatternRows<'_>,
        width: usize,
        lay: impl FnOnce(&StepsGrid<'_>, &[RowName], &RowsGridView<'_>) -> StepGrid,
    ) -> (Vec<Text>, StepGrid) {
        let every_row = rows.every_row();
        let roll = self.roll();
        let label_width = self.label_width(rows, &roll);
        let count = roll.pattern.step_count() as usize;
        let shown = PatternGridWidths::with_label(label_width).steps_across(width);
        let (first, last) = self.shown_steps(count, shown);
        let (_, cursor) = rows.reachable_row(self.cursor.row);
        let lines = vec![places_line(&[steps_shown_text(count, first, last)], width)];
        let beats = BeatSteps::of(roll.pattern, self.scope);
        let grid = StepsGrid { rows };
        let view = RowsGridView {
            span: StepSpan { first, last, beats: &beats },
            row: &cursor,
            step: self.cursor.step,
            label_width: label_width.max(grid.widest_label()),
        };
        (lines, lay(&grid, &every_row[PINNED_ROWS..], &view))
    }
}
