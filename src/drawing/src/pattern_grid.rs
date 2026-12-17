// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the lines, step numbers and cells that the pattern editor's grids are made of.

use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_strings::{labels, marks};

use crate::boxes::{junction, Arms, Weight};
use crate::drawn::{Role, DOTS_ACROSS};
use crate::frame::Frame;
use crate::text::Text;
use crate::theme::style_of;
use crate::{fit, fit_aligned, Align, Styles, SPACE};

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

/// Without `joints`, the line is unbroken.
pub struct RuledLine {
    pub kind: RuledLineKind,
    pub first: usize,
    pub last: usize,
    pub beats: BeatSteps,
    pub joints: bool,
}

/// The line drawn at the left of a step: double where it starts a bar, light where it starts a beat, and light and dim
/// between any other two steps, with its style.
fn step_edge(beats: &BeatSteps, step: usize) -> (Weight, &'static str) {
    match step_line_role(beats, step) {
        Role::BarLine => (Weight::Double, Styles::PLAIN),
        Role::BeatLine => (Weight::Light, Styles::PLAIN),
        _ => (Weight::Light, Styles::DIM),
    }
}

/// What the line at the left of a step is: a bar line where the step starts a bar, a beat line where it starts a beat,
/// and a step line between any other two steps.
pub fn step_line_role(beats: &BeatSteps, step: usize) -> Role {
    if beats.is_bar(step) {
        Role::BarLine
    } else if beats.is_beat(step) {
        Role::BeatLine
    } else {
        Role::StepLine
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
}

impl RuledLineKind {
    fn shape(self) -> RuleShape {
        let (weight, ends, joints) = match self {
            RuledLineKind::Top => (Weight::Light, LineExtent::DOWN, LineExtent::DOWN),
            RuledLineKind::Inner | RuledLineKind::Plain => {
                (Weight::Light, LineExtent::BOTH, LineExtent::BOTH)
            }
            RuledLineKind::Bottom => (Weight::Light, LineExtent::UP, LineExtent::UP),
            RuledLineKind::Closing => (Weight::Light, LineExtent::BOTH, LineExtent::UP),
            RuledLineKind::Opening => (Weight::Light, LineExtent::BOTH, LineExtent::DOWN),
            RuledLineKind::Heading => (Weight::Double, LineExtent::BOTH, LineExtent::BOTH),
        };
        RuleShape { weight, ends, joints }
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
    let mut line = Text::default();
    let left = junction(shape.ends.arms(Weight::Light).with(horizontal_arms(Weight::None, weight)));
    line.append(&format!("{left}{}", run.repeat(widths.label)), Styles::DIM);
    for step in rule.first..rule.last {
        if rule.joints {
            let (edge, style) = step_edge(&rule.beats, step);
            line.append(joint(edge, weight), style);
        } else {
            line.append(run, Styles::DIM);
        }
        line.append(&run.repeat(widths.cell), Styles::DIM);
    }
    let right = shape.ends.arms(Weight::Light).with(horizontal_arms(weight, Weight::None));
    line.append(junction(right), Styles::DIM);
    line
}

/// How a grid's frame and the lines between its steps are drawn: as box characters in its text, or as shapes over it,
/// the text leaving their columns blank.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EdgeDrawing {
    Characters,
    Shapes,
}

impl EdgeDrawing {
    /// The character of a line of a weight in a style, or a blank where the line is a shape.
    fn append(self, line: &mut Text, weight: Weight, style: &str) {
        match self {
            EdgeDrawing::Characters => line.append(Frame::new(weight).bar(), style),
            EdgeDrawing::Shapes => line.append(SPACE, Styles::PLAIN),
        };
    }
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
    edges: EdgeDrawing,
) -> Text {
    let StepSpan { first, last, beats } = span;
    let mut line = Text::default();
    edges.append(&mut line, Weight::Light, Styles::DIM);
    line.append(&fit(labels::MSG_STEP_HEADING, widths.label), Styles::BOLD);
    for step in first..last {
        let (weight, style) = step_edge(beats, step);
        edges.append(&mut line, weight, style);
        let style = if Some(step) == sounding {
            Styles::READ_HEAD
        } else if beats.is_beat(step) {
            Styles::BOLD
        } else {
            Styles::PLAIN
        };
        line.append(&fit_aligned(&(step + 1).to_string(), widths.cell, Align::Center), style);
    }
    edges.append(&mut line, Weight::Light, Styles::DIM);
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
            let (weight, style) = step_edge(&row.beats, step);
            EdgeDrawing::Characters.append(&mut line, weight, style);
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

/// What stands before a cell of the piano roll: the line at the left of its step, or a note that covers it, drawn as
/// the note's box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellEdge {
    Divider,
    Covered,
}

/// What a cell of the piano roll holds: a note of the pitch, a note whose chord's root is moved or left out, one of a
/// chord's other notes, nothing, or nothing where the pitch is outside the pattern's range.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellKind {
    Note,
    Hollow,
    Ghost,
    Empty,
    OutOfRange,
}

impl CellKind {
    /// The role of the box a note of this kind is drawn as; none for a cell without a note.
    pub fn note_role(self) -> Option<Role> {
        match self {
            CellKind::Note => Some(Role::Note),
            CellKind::Hollow => Some(Role::HollowNote),
            CellKind::Ghost => Some(Role::ChordNote),
            CellKind::Empty | CellKind::OutOfRange => None,
        }
    }
}

/// A cell of the piano roll: what it holds, the mark on a note's first cell, the step the note on it starts on, how
/// many dots across of the cell the note fills, and whether the cursor is on it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RollCell {
    pub kind: CellKind,
    pub mark: Option<String>,
    pub start: Option<usize>,
    pub dots: u32,
    pub selected: bool,
}

/// The dots across a whole cell of the piano roll.
pub const CELL_DOTS: u32 = CELL_WIDTH as u32 * DOTS_ACROSS;

impl RollCell {
    pub fn of(kind: CellKind, selected: bool) -> RollCell {
        RollCell { kind, mark: None, start: None, dots: CELL_DOTS, selected }
    }

    /// The column in the cell its mark stands at: the middle, or the last column the note fills where it ends sooner.
    pub fn mark_column(&self) -> usize {
        let filled = (self.dots / DOTS_ACROSS) as usize;
        MARK_COLUMN.min(filled.saturating_sub(1))
    }
}

pub struct RollRow {
    pub pitch: i64,
    pub label: String,
    pub label_kind: LabelKind,
    pub steps: Vec<(usize, CellEdge, RollCell)>,
    pub beats: BeatSteps,
    /// Whether the row's pitch is the lowest of its octave, the octave's boundary drawn under it.
    pub starts_an_octave: bool,
}

impl RollRow {
    /// What stands before the row's cell on a step; none for a step off screen.
    pub fn edge_at(&self, step: usize) -> Option<CellEdge> {
        self.steps.iter().find(|(each, _, _)| *each == step).map(|(_, edge, _)| *edge)
    }
}

/// A pitch's row of the piano roll as text: its label and the marks on notes, the lines between its steps and the
/// notes themselves drawn as shapes over it.
pub fn roll_row_line(row: &RollRow, label_width: usize) -> Text {
    let mut line = Text::plain(SPACE);
    row.label_kind.append_label(&mut line, &row.label, label_width);
    for (_, _, cell) in &row.steps {
        line.append(SPACE, Styles::PLAIN);
        if cell.kind == CellKind::OutOfRange {
            line.append(marks::MSG_OUT_OF_RANGE_CELL, Styles::DIM);
        } else {
            let mut characters = vec![SPACE.to_string(); CELL_WIDTH];
            if let Some(mark) = &cell.mark {
                characters[cell.mark_column()] = mark.clone();
            }
            line.append(&fit(&characters.concat(), CELL_WIDTH), Styles::PLAIN);
        }
    }
    line.append(SPACE, Styles::PLAIN);
    line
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
