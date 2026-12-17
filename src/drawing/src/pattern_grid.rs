// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the lines, step numbers and cells that the pattern editor's grids are made of.

use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks, named};

use crate::boxes::{arms_of, junction, Arms, Weight};
use crate::drawn::Role;
use crate::frame::Frame;
use crate::text::{cell_width, Text};
use crate::theme::style_of;
use crate::{fit, fit_aligned, Align, Styles, FULL_BLOCK, SPACE};

const LIGHT_SHADE: char = '░';
const DARK_SHADE: char = '▓';
const MEDIUM_SHADE: char = '▒';

pub const CELL_WIDTH: usize = 5;
pub const MARK_COLUMN: usize = CELL_WIDTH / 2;
pub const EDGE_WIDTH: usize = 1;

/// How wide a grid draws its column of labels and each step's cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternGridWidths {
    pub label: usize,
    pub cell: usize,
}

impl PatternGridWidths {
    pub fn with_label(label: usize) -> PatternGridWidths {
        PatternGridWidths { label, cell: CELL_WIDTH }
    }

    /// Where a step's cell starts, in a grid whose first step on screen is `first`.
    pub fn cell_column(self, first: usize, step: usize) -> Option<usize> {
        let steps_before = step.checked_sub(first)?;
        Some(EDGE_WIDTH + self.label + steps_before * (self.cell + EDGE_WIDTH) + EDGE_WIDTH)
    }

    /// How many steps fit across a width, at least one.
    pub fn steps_across(self, width: usize) -> usize {
        let edges_and_label = EDGE_WIDTH + self.label + EDGE_WIDTH;
        (width.saturating_sub(edges_and_label) / (self.cell + EDGE_WIDTH)).max(1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuledLineKind {
    Top,
    Inner,
    Bottom,
    Closing,
    Opening,
    Plain,
    Heading,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LabelKind {
    Plain,
    Bold,
    Reversed,
    Dim,
    /// The row of the cursor, marked with it.
    Cursor,
    /// The row chosen while the cursor is in another part of the grid.
    Chosen,
}

impl LabelKind {
    fn style(self) -> &'static str {
        match self {
            LabelKind::Plain => Styles::PLAIN,
            LabelKind::Cursor | LabelKind::Chosen => style_of(Role::Cursor),
            LabelKind::Bold => Styles::BOLD,
            LabelKind::Reversed => Styles::REVERSE,
            LabelKind::Dim => Styles::DIM,
        }
    }

    fn mark(self) -> &'static str {
        match self {
            LabelKind::Cursor => marks::MSG_ROW_CURSOR_MARK,
            LabelKind::Chosen => marks::MSG_CHOSEN_ROW_MARK,
            LabelKind::Plain | LabelKind::Bold | LabelKind::Reversed | LabelKind::Dim => SPACE,
        }
    }

    fn append_label(self, line: &mut Text, label: &str, width: usize) {
        line.append(&fit(&format!("{}{label}", self.mark()), width), self.style());
    }
}

/// `boxed` is the step with the cursor, whose box this line closes. Without `joints`, the line is
/// unbroken.
pub struct RuledLine {
    pub kind: RuledLineKind,
    pub first: usize,
    pub last: usize,
    pub beats: BeatSteps,
    pub boxed: Option<usize>,
    pub joints: bool,
}

/// The line drawn at the left of a step: double where it starts a bar, light where it starts a beat, and light and dim
/// between any other two steps, with its style.
fn step_edge(beats: &BeatSteps, step: usize) -> (Weight, &'static str) {
    if beats.is_bar(step) {
        (Weight::Double, Styles::PLAIN)
    } else if beats.is_beat(step) {
        (Weight::Light, Styles::PLAIN)
    } else {
        (Weight::Light, Styles::DIM)
    }
}

#[derive(Clone, Copy)]
struct LineExtent {
    up: bool,
    down: bool,
}

impl LineExtent {
    const UP: LineExtent = LineExtent { up: true, down: false };
    const DOWN: LineExtent = LineExtent { up: false, down: true };
    const BOTH: LineExtent = LineExtent { up: true, down: true };

    fn arms(self, weight: Weight) -> Arms {
        let arm = |reaches: bool| if reaches { weight } else { Weight::None };
        Arms { up: arm(self.up), down: arm(self.down), ..Arms::default() }
    }
}

struct RuleShape {
    weight: Weight,
    ends: LineExtent,
    joints: LineExtent,
    boxes: bool,
}

impl RuledLineKind {
    fn shape(self) -> RuleShape {
        let (weight, ends, joints, boxes) = match self {
            RuledLineKind::Top => (Weight::Light, LineExtent::DOWN, LineExtent::DOWN, false),
            RuledLineKind::Inner => (Weight::Light, LineExtent::BOTH, LineExtent::BOTH, true),
            RuledLineKind::Bottom => (Weight::Light, LineExtent::UP, LineExtent::UP, true),
            RuledLineKind::Closing => (Weight::Light, LineExtent::BOTH, LineExtent::UP, false),
            RuledLineKind::Opening => (Weight::Light, LineExtent::BOTH, LineExtent::DOWN, false),
            RuledLineKind::Plain => (Weight::Light, LineExtent::BOTH, LineExtent::BOTH, false),
            RuledLineKind::Heading => (Weight::Double, LineExtent::BOTH, LineExtent::BOTH, true),
        };
        RuleShape { weight, ends, joints, boxes }
    }
}

fn horizontal_arms(left: Weight, right: Weight) -> Arms {
    Arms { left, right, ..Arms::default() }
}

pub fn rule_line(rule: &RuledLine, widths: PatternGridWidths) -> Text {
    let shape = rule.kind.shape();
    let weight = shape.weight;
    let run = junction(Arms::horizontal(weight));
    let joint = |up_down: Weight, across: Weight| {
        junction(shape.joints.arms(up_down).with(Arms::horizontal(across)))
    };
    let boxed_joint = if shape.boxes { joint(Weight::Double, Weight::Double) } else { "" };
    let mut line = Text::default();
    let left = junction(shape.ends.arms(Weight::Light).with(horizontal_arms(Weight::None, weight)));
    line.append(&format!("{left}{}", run.repeat(widths.label)), Styles::DIM);
    for step in rule.first..rule.last {
        if rule.boxed.is_some_and(|boxed| step == boxed || step == boxed + 1) {
            line.append(boxed_joint, Styles::PLAIN);
        } else if !rule.joints {
            line.append(run, Styles::DIM);
        } else {
            let (edge, style) = step_edge(&rule.beats, step);
            line.append(joint(edge, weight), style);
        }
        if rule.boxed == Some(step) {
            let double_run = Frame::new(Weight::Double).run(widths.cell);
            line.append(&double_run, Styles::SELECTED_EDGE);
        } else {
            line.append(&run.repeat(widths.cell), Styles::DIM);
        }
    }
    let ends_boxed = rule.boxed.is_some_and(|boxed| boxed + 1 == rule.last);
    if ends_boxed && shape.boxes {
        let right =
            shape.ends.arms(Weight::Double).with(horizontal_arms(Weight::Double, Weight::None));
        line.append(junction(right), Styles::PLAIN);
    } else if ends_boxed {
        line.append("", Styles::PLAIN);
    } else {
        let right = shape.ends.arms(Weight::Light).with(horizontal_arms(weight, Weight::None));
        line.append(junction(right), Styles::DIM);
    }
    line
}

fn append_edge(line: &mut Text, step: usize, beats: &BeatSteps) {
    let (edge, style) = step_edge(beats, step);
    line.append(Frame::new(edge).bar(), style);
}

#[derive(Clone, Copy)]
pub struct StepSpan<'a> {
    pub first: usize,
    pub last: usize,
    pub beats: &'a BeatSteps,
}

pub fn step_numbers_line(
    span: StepSpan<'_>,
    sounding: Option<usize>,
    widths: PatternGridWidths,
) -> Text {
    let StepSpan { first, last, beats } = span;
    let mut line = Text::default();
    line.append(Frame::new(Weight::Light).bar(), Styles::DIM);
    line.append(&fit(labels::MSG_STEP_HEADING, widths.label), Styles::BOLD);
    for step in first..last {
        append_edge(&mut line, step, beats);
        let style = if Some(step) == sounding {
            Styles::READ_HEAD
        } else if beats.is_beat(step) {
            Styles::BOLD
        } else {
            Styles::PLAIN
        };
        line.append(&fit_aligned(&(step + 1).to_string(), widths.cell, Align::Center), style);
    }
    line.append(Frame::new(Weight::Light).bar(), Styles::DIM);
    line
}

pub struct RowLines {
    pub labels: Vec<String>,
    pub label_kinds: Vec<LabelKind>,
    pub heading: bool,
    pub cells: Vec<Vec<String>>,
    pub first: usize,
    pub last: usize,
    pub beats: BeatSteps,
    pub selected: Option<(usize, usize)>,
    pub blocked: Vec<usize>,
    /// The steps whose cells show the value their track or song gives, having none of their own.
    pub inherited: Vec<usize>,
}

pub fn row_lines(row: &RowLines, widths: PatternGridWidths) -> Vec<Text> {
    let mut lines = Vec::new();
    for (line_index, label) in row.labels.iter().enumerate() {
        let mut line = Text::default();
        line.append(Frame::new(Weight::Light).bar(), Styles::DIM);
        row.label_kinds[line_index].append_label(&mut line, label, widths.label);
        if row.heading {
            line.append(&SPACE.repeat((row.last - row.first) * (widths.cell + 1)), Styles::PLAIN);
            line.append(Frame::new(Weight::Light).bar(), Styles::DIM);
            lines.push(line);
            continue;
        }
        for step in row.first..row.last {
            append_edge(&mut line, step, &row.beats);
            let text =
                fit_aligned(&row.cells[step - row.first][line_index], widths.cell, Align::Center);
            let style = if row.selected == Some((step, line_index)) {
                Styles::REVERSE
            } else if row.blocked.contains(&step) {
                Styles::DIM
            } else if row.inherited.contains(&step) {
                style_of(Role::Inherited)
            } else {
                Styles::PLAIN
            };
            line.append(&text, style);
        }
        line.append(Frame::new(Weight::Light).bar(), Styles::DIM);
        lines.push(line);
    }
    lines
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellEdge {
    Divider,
    Note,
    Hollow,
    Ghost,
    Cursor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellKind {
    Note,
    Ghost,
    Empty,
    OutOfRange,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RollCell {
    pub kind: CellKind,
    pub mark: Option<String>,
    pub hollow: bool,
    pub columns: usize,
    pub selected: bool,
}

impl RollCell {
    pub fn of(kind: CellKind, selected: bool) -> RollCell {
        RollCell { kind, mark: None, hollow: false, columns: CELL_WIDTH, selected }
    }
}

pub struct RollRow {
    pub pitch: i64,
    pub label: String,
    pub label_kind: LabelKind,
    pub steps: Vec<(usize, CellEdge, RollCell)>,
    pub beats: BeatSteps,
    pub last_edge: CellEdge,
}

pub fn roll_row_line(row: &RollRow, label_width: usize) -> Text {
    let mut line = Text::default();
    line.append(Frame::new(Weight::Light).bar(), Styles::DIM);
    row.label_kind.append_label(&mut line, &row.label, label_width);
    for (step, edge, cell) in &row.steps {
        match edge {
            CellEdge::Divider => append_edge(&mut line, *step, &row.beats),
            CellEdge::Note => {
                line.append(marks::MSG_NOTE_EDGE, Styles::PLAIN);
            }
            CellEdge::Hollow => {
                line.append(marks::MSG_NOTE_HOLLOW, Styles::PLAIN);
            }
            CellEdge::Ghost => {
                line.append(marks::MSG_GHOST_LINE, Styles::CHORD_NOTE);
            }
            CellEdge::Cursor => {
                line.append(Frame::new(Weight::Double).bar(), Styles::SELECTED_EDGE);
            }
        }
        if cell.kind == CellKind::OutOfRange {
            line.append(marks::MSG_OUT_OF_RANGE_CELL, Styles::DIM);
        } else {
            line.append_text(&roll_cell(cell));
        }
    }
    if row.last_edge == CellEdge::Cursor {
        line.append(Frame::new(Weight::Double).bar(), Styles::SELECTED_EDGE);
    } else {
        line.append(Frame::new(Weight::Light).bar(), Styles::DIM);
    }
    line
}

pub fn roll_cell(cell: &RollCell) -> Text {
    match cell.kind {
        CellKind::Note => {
            let bar = solid_note_cell(cell);
            if cell.hollow {
                bar.translated(&[(FULL_BLOCK, LIGHT_SHADE), (DARK_SHADE, MEDIUM_SHADE)])
            } else {
                bar
            }
        }
        CellKind::Ghost => Text::styled(
            &fit(&marks::MSG_GHOST_LINE.repeat(cell.columns), CELL_WIDTH),
            if cell.selected { Styles::REVERSE } else { Styles::CHORD_NOTE },
        ),
        CellKind::OutOfRange => Text::styled(marks::MSG_OUT_OF_RANGE_CELL, Styles::DIM),
        CellKind::Empty if cell.selected => {
            Text::styled(&SPACE.repeat(CELL_WIDTH), Styles::REVERSE)
        }
        CellKind::Empty => Text::plain(&SPACE.repeat(CELL_WIDTH)),
    }
}

fn solid_note_cell(cell: &RollCell) -> Text {
    match (&cell.mark, cell.columns == CELL_WIDTH) {
        (None, true) => Text::plain(if cell.selected {
            marks::MSG_NOTE_UNDER_CURSOR
        } else {
            marks::MSG_NOTE_CELL
        }),
        (Some(mark), true) => {
            let template = if cell.selected {
                marks::MSG_NOTE_UNDER_CURSOR_WITH_MARK
            } else {
                marks::MSG_NOTE_CELL_WITH_MARK
            };
            let mut bar = Text::plain(&named(template, &[(fill::MARK, mark.as_str().into())]));
            bar.stylize(Styles::REVERSE, MARK_COLUMN, MARK_COLUMN + cell_width(mark));
            bar
        }
        (mark, false) => {
            let block = if cell.selected { marks::MSG_CURSOR_BLOCK } else { marks::MSG_NOTE_EDGE };
            let mut characters: Vec<String> = vec![block.to_string(); cell.columns];
            let column = MARK_COLUMN.min(cell.columns.saturating_sub(1));
            if let Some(mark) = mark {
                characters[column] = mark.clone();
            }
            let mut bar = Text::plain(&fit(&characters.concat(), CELL_WIDTH));
            if let Some(mark) = mark {
                bar.stylize(Styles::REVERSE, column, column + cell_width(mark));
            }
            bar
        }
    }
}

/// A line with one cell's character drawn as a mark in a style.
fn marked_at(line: &Text, column: usize, mark: &str, style: &str) -> Text {
    let mut changed = line.slice(0, column);
    changed.append(mark, style);
    changed.append_text(&line.slice(column + 1, line.len()));
    changed
}

pub fn with_keyswitch_lights(line: &Text, columns: &[usize]) -> Text {
    let mark = |line: Text, column: &usize| {
        marked_at(&line, *column, marks::MSG_KEYSWITCH_LIGHT, Styles::KEYSWITCH_LIGHT)
    };
    columns.iter().fold(line.clone(), mark)
}

/// A row with the read head's bar at a column, but over a note's cell.
pub fn with_read_head(line: Text, column: usize) -> Text {
    match line.char_at(column) {
        Some(character) if !"█▓░▒".contains(character) => {
            marked_at(&line, column, marks::MSG_READ_HEAD, Styles::READ_HEAD)
        }
        _ => line,
    }
}

/// A rule the read head's bar crosses at a column, its box character joined to the bar's arms, up to the row above or
/// down to the row below.
pub fn with_read_head_across(line: Text, column: usize, bar: Arms) -> Text {
    let arms = line.char_at(column).and_then(|character| arms_of(&character.to_string()));
    match arms {
        Some(arms) => marked_at(&line, column, junction(arms.with(bar)), Styles::READ_HEAD),
        None => line,
    }
}
