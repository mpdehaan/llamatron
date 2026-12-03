// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the lines, step numbers and cells that the pattern editor's grids are made of.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::screen::drawing::{fit, fit_aligned, Align, Style, FULL_BLOCK, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::{junction, Arms, Weight};
use crate::widgets::panels::frame::Frame;
use crate::widgets::theme::{style_of, Role};

const LIGHT_SHADE: char = '░';
const DARK_SHADE: char = '▓';
const MEDIUM_SHADE: char = '▒';

pub const CELL_WIDTH: usize = 5;
pub const MARK_COLUMN: usize = CELL_WIDTH / 2;
pub const EDGE_WIDTH: usize = 1;

/// How wide a grid draws its column of labels and each step's cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridWidths {
    pub label: usize,
    pub cell: usize,
}

impl GridWidths {
    pub fn with_label(label: usize) -> GridWidths {
        GridWidths {
            label,
            cell: CELL_WIDTH,
        }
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
pub enum RuleKind {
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
            LabelKind::Plain => Style::PLAIN,
            LabelKind::Cursor | LabelKind::Chosen => style_of(Role::Cursor),
            LabelKind::Bold => Style::BOLD,
            LabelKind::Reversed => Style::REVERSE,
            LabelKind::Dim => Style::DIM,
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
        line.append(
            &fit(&format!("{}{label}", self.mark()), width),
            self.style(),
        );
    }
}

/// `boxed` is the step with the cursor, whose box this line closes. Without `joints`, the line is
/// unbroken.
pub struct Rule {
    pub kind: RuleKind,
    pub first: usize,
    pub last: usize,
    pub beats: Vec<usize>,
    pub boxed: Option<usize>,
    pub joints: bool,
}

#[derive(Clone, Copy)]
struct Reach {
    up: bool,
    down: bool,
}

impl Reach {
    const UP: Reach = Reach {
        up: true,
        down: false,
    };
    const DOWN: Reach = Reach {
        up: false,
        down: true,
    };
    const BOTH: Reach = Reach {
        up: true,
        down: true,
    };

    fn arms(self, weight: Weight) -> Arms {
        let arm = |reaches: bool| if reaches { weight } else { Weight::None };
        Arms {
            up: arm(self.up),
            down: arm(self.down),
            ..Arms::default()
        }
    }
}

struct RuleShape {
    weight: Weight,
    ends: Reach,
    joints: Reach,
    boxes: bool,
}

impl RuleKind {
    fn shape(self) -> RuleShape {
        let (weight, ends, joints, boxes) = match self {
            RuleKind::Top => (Weight::Light, Reach::DOWN, Reach::DOWN, false),
            RuleKind::Inner => (Weight::Light, Reach::BOTH, Reach::BOTH, true),
            RuleKind::Bottom => (Weight::Light, Reach::UP, Reach::UP, true),
            RuleKind::Closing => (Weight::Light, Reach::BOTH, Reach::UP, false),
            RuleKind::Opening => (Weight::Light, Reach::BOTH, Reach::DOWN, false),
            RuleKind::Plain => (Weight::Light, Reach::BOTH, Reach::BOTH, false),
            RuleKind::Heading => (Weight::Double, Reach::BOTH, Reach::BOTH, true),
        };
        RuleShape {
            weight,
            ends,
            joints,
            boxes,
        }
    }
}

fn horizontal_arms(left: Weight, right: Weight) -> Arms {
    Arms {
        left,
        right,
        ..Arms::default()
    }
}

pub fn rule_line(rule: &Rule, widths: GridWidths) -> Text {
    let shape = rule.kind.shape();
    let weight = shape.weight;
    let run = junction(Arms::horizontal(weight));
    let joint = |up_down: Weight, across: Weight| {
        junction(shape.joints.arms(up_down).with(Arms::horizontal(across)))
    };
    let boxed_joint = if shape.boxes {
        joint(Weight::Double, Weight::Double)
    } else {
        ""
    };
    let mut line = Text::default();
    let left = junction(
        shape
            .ends
            .arms(Weight::Light)
            .with(horizontal_arms(Weight::None, weight)),
    );
    line.append(&format!("{left}{}", run.repeat(widths.label)), Style::DIM);
    for step in rule.first..rule.last {
        if rule
            .boxed
            .is_some_and(|boxed| step == boxed || step == boxed + 1)
        {
            line.append(boxed_joint, Style::PLAIN);
        } else if !rule.joints {
            line.append(run, Style::DIM);
        } else if rule.beats.contains(&step) {
            line.append(joint(Weight::Double, weight), Style::PLAIN);
        } else {
            line.append(joint(Weight::Light, weight), Style::DIM);
        }
        if rule.boxed == Some(step) {
            let double_run = Frame::new(Weight::Double).run(widths.cell);
            line.append(&double_run, Style::SELECTED_EDGE);
        } else {
            line.append(&run.repeat(widths.cell), Style::DIM);
        }
    }
    let ends_boxed = rule.boxed.is_some_and(|boxed| boxed + 1 == rule.last);
    if ends_boxed && shape.boxes {
        let right = shape
            .ends
            .arms(Weight::Double)
            .with(horizontal_arms(Weight::Double, Weight::None));
        line.append(junction(right), Style::PLAIN);
    } else if ends_boxed {
        line.append("", Style::PLAIN);
    } else {
        let right = shape
            .ends
            .arms(Weight::Light)
            .with(horizontal_arms(weight, Weight::None));
        line.append(junction(right), Style::DIM);
    }
    line
}

fn append_edge(line: &mut Text, step: usize, beats: &[usize]) {
    if beats.contains(&step) {
        line.append(Frame::new(Weight::Double).bar(), Style::PLAIN);
    } else {
        line.append(Frame::new(Weight::Light).bar(), Style::DIM);
    }
}

#[derive(Clone, Copy)]
pub struct StepSpan<'a> {
    pub first: usize,
    pub last: usize,
    pub beats: &'a [usize],
}

pub fn step_numbers_line(span: StepSpan<'_>, sounding: Option<usize>, widths: GridWidths) -> Text {
    let StepSpan { first, last, beats } = span;
    let mut line = Text::default();
    line.append(Frame::new(Weight::Light).bar(), Style::DIM);
    line.append(&fit(labels::MSG_STEP_HEADING, widths.label), Style::BOLD);
    for step in first..last {
        append_edge(&mut line, step, beats);
        let style = if Some(step) == sounding {
            Style::READ_HEAD
        } else if beats.contains(&step) {
            Style::BOLD
        } else {
            Style::PLAIN
        };
        line.append(
            &fit_aligned(&(step + 1).to_string(), widths.cell, Align::Center),
            style,
        );
    }
    line.append(Frame::new(Weight::Light).bar(), Style::DIM);
    line
}

pub struct RowLines {
    pub labels: Vec<String>,
    pub label_kinds: Vec<LabelKind>,
    pub heading: bool,
    pub cells: Vec<Vec<String>>,
    pub first: usize,
    pub last: usize,
    pub beats: Vec<usize>,
    pub selected: Option<(usize, usize)>,
    pub blocked: Vec<usize>,
}

pub fn row_lines(row: &RowLines, widths: GridWidths) -> Vec<Text> {
    let mut lines = Vec::new();
    for (line_index, label) in row.labels.iter().enumerate() {
        let mut line = Text::default();
        line.append(Frame::new(Weight::Light).bar(), Style::DIM);
        row.label_kinds[line_index].append_label(&mut line, label, widths.label);
        if row.heading {
            line.append(
                &SPACE.repeat((row.last - row.first) * (widths.cell + 1)),
                Style::PLAIN,
            );
            line.append(Frame::new(Weight::Light).bar(), Style::DIM);
            lines.push(line);
            continue;
        }
        for step in row.first..row.last {
            append_edge(&mut line, step, &row.beats);
            let text = fit_aligned(
                &row.cells[step - row.first][line_index],
                widths.cell,
                Align::Center,
            );
            let style = if row.selected == Some((step, line_index)) {
                Style::REVERSE
            } else if row.blocked.contains(&step) {
                Style::DIM
            } else {
                Style::PLAIN
            };
            line.append(&text, style);
        }
        line.append(Frame::new(Weight::Light).bar(), Style::DIM);
        lines.push(line);
    }
    lines
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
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
        RollCell {
            kind,
            mark: None,
            hollow: false,
            columns: CELL_WIDTH,
            selected,
        }
    }
}

pub struct RollRow {
    pub label: String,
    pub label_kind: LabelKind,
    pub steps: Vec<(usize, Edge, RollCell)>,
    pub beats: Vec<usize>,
    pub last_edge: Edge,
}

pub fn roll_row_line(row: &RollRow, label_width: usize) -> Text {
    let mut line = Text::default();
    line.append(Frame::new(Weight::Light).bar(), Style::DIM);
    row.label_kind
        .append_label(&mut line, &row.label, label_width);
    for (step, edge, cell) in &row.steps {
        match edge {
            Edge::Divider if row.beats.contains(step) => {
                line.append(Frame::new(Weight::Double).bar(), Style::PLAIN);
            }
            Edge::Divider => {
                line.append(Frame::new(Weight::Light).bar(), Style::DIM);
            }
            Edge::Note => {
                line.append(marks::MSG_NOTE_EDGE, Style::PLAIN);
            }
            Edge::Hollow => {
                line.append(marks::MSG_NOTE_HOLLOW, Style::PLAIN);
            }
            Edge::Ghost => {
                line.append(marks::MSG_GHOST_LINE, Style::CHORD_NOTE);
            }
            Edge::Cursor => {
                line.append(Frame::new(Weight::Double).bar(), Style::SELECTED_EDGE);
            }
        }
        if cell.kind == CellKind::OutOfRange {
            line.append(marks::MSG_OUT_OF_RANGE_CELL, Style::DIM);
        } else {
            line.append_text(&roll_cell(cell));
        }
    }
    if row.last_edge == Edge::Cursor {
        line.append(Frame::new(Weight::Double).bar(), Style::SELECTED_EDGE);
    } else {
        line.append(Frame::new(Weight::Light).bar(), Style::DIM);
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
            if cell.selected {
                Style::REVERSE
            } else {
                Style::CHORD_NOTE
            },
        ),
        CellKind::OutOfRange => Text::styled(marks::MSG_OUT_OF_RANGE_CELL, Style::DIM),
        CellKind::Empty if cell.selected => Text::styled(&SPACE.repeat(CELL_WIDTH), Style::REVERSE),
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
            bar.stylize(Style::REVERSE, MARK_COLUMN, MARK_COLUMN + cell_width(mark));
            bar
        }
        (mark, false) => {
            let block = if cell.selected {
                marks::MSG_CURSOR_BLOCK
            } else {
                marks::MSG_NOTE_EDGE
            };
            let mut characters: Vec<String> = vec![block.to_string(); cell.columns];
            let column = MARK_COLUMN.min(cell.columns.saturating_sub(1));
            if let Some(mark) = mark {
                characters[column] = mark.clone();
            }
            let mut bar = Text::plain(&fit(&characters.concat(), CELL_WIDTH));
            if let Some(mark) = mark {
                bar.stylize(Style::REVERSE, column, column + cell_width(mark));
            }
            bar
        }
    }
}

pub fn with_keyswitch_lights(line: &Text, columns: &[usize]) -> Text {
    let mut changed = line.clone();
    for column in columns {
        let after = changed.slice(column + 1, changed.len());
        let mut before = changed.slice(0, *column);
        before.append(marks::MSG_KEYSWITCH_LIGHT, Style::KEYSWITCH_LIGHT);
        before.append_text(&after);
        changed = before;
    }
    changed
}

pub fn with_read_head(lines: Vec<Text>, column: usize) -> Vec<Text> {
    lines
        .into_iter()
        .map(|line| {
            let character = line.char_at(column);
            if character.is_none() || character.is_some_and(|character| "█▓░▒".contains(character))
            {
                return line;
            }
            let mut changed = line.slice(0, column);
            changed.append(marks::MSG_READ_HEAD, Style::READ_HEAD);
            changed.append_text(&line.slice(column + 1, line.len()));
            changed
        })
        .collect()
}
