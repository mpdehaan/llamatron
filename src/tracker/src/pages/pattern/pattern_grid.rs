// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's grid: its rules, a double joint
//! where a step starts a beat and the cursor's cell boxed in double rules, the line of step numbers, the rows view's rows and
//! the piano roll's rows, each a label column and a cell per step.

use llamatron_names::fill;
use llamatron_strings::{labels, marks, named};

use crate::ui::drawing::{fit, fit_aligned, Align, Style, FULL_BLOCK, SPACE};
use crate::ui::text::{cell_width, Text};
use crate::widgets::boxes::junction;
use crate::widgets::boxes::Arms;
use crate::widgets::boxes::Weight;
use crate::widgets::panels::frame::Frame;

/// A note's bar drawn shaded and hollow: the hollow forms of the full block and the heavy shade, and the heavy shade.
const LIGHT_SHADE: char = '░';
const DARK_SHADE: char = '▓';
const MEDIUM_SHADE: char = '▒';

pub const CELL_WIDTH: usize = 5;
pub const MARK_COLUMN: usize = CELL_WIDTH / 2;
pub const EDGE_WIDTH: usize = 1;

/// Where a rule runs.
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

/// How a label is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LabelKind {
    Plain,
    Bold,
    Reversed,
    Dim,
}

impl LabelKind {
    fn style(self) -> &'static str {
        match self {
            LabelKind::Plain => Style::PLAIN,
            LabelKind::Bold => Style::BOLD,
            LabelKind::Reversed => Style::REVERSE,
            LabelKind::Dim => Style::DIM,
        }
    }
}

/// A rule across the grid: its kind, its steps, the steps that start a beat, the cursor's step it boxes, and whether it has
/// joints.
pub struct Rule {
    pub kind: RuleKind,
    pub first: usize,
    pub last: usize,
    pub beats: Vec<usize>,
    pub boxed: Option<usize>,
    pub joints: bool,
}

/// Which ways a rule's corners or joints reach from it: up into the row over it, down into the row under it.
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

    /// The arms reaching this way, of a weight.
    fn arms(self, weight: Weight) -> Arms {
        let arm = |reaches: bool| if reaches { weight } else { Weight::None };
        Arms {
            up: arm(self.up),
            down: arm(self.down),
            ..Arms::default()
        }
    }
}

/// A rule kind's shape: the rule's weight, which ways its two ends and its joints reach, and whether the cursor's step
/// can be boxed on it.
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

/// The arms reaching left and right of a weight, either or both.
fn sideways(left: Weight, right: Weight) -> Arms {
    Arms {
        left,
        right,
        ..Arms::default()
    }
}

/// A rule across the grid, its characters worked out from its kind's shape: a beat's joint double up and down, and the
/// boxed cursor step's joints and run double all round, as the box drawn around it is.
pub fn rule_line(rule: &Rule, label_width: usize) -> Text {
    let shape = rule.kind.shape();
    let weight = shape.weight;
    let run = junction(Arms::across(weight));
    let joint = |up_down: Weight, across: Weight| {
        junction(shape.joints.arms(up_down).with(Arms::across(across)))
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
            .with(sideways(Weight::None, weight)),
    );
    line.append(&format!("{left}{}", run.repeat(label_width)), Style::DIM);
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
            let double_run = Frame::of(Weight::Double).run(CELL_WIDTH);
            line.append(&double_run, Style::SELECTED_EDGE);
        } else {
            line.append(&run.repeat(CELL_WIDTH), Style::DIM);
        }
    }
    let ends_boxed = rule.boxed.is_some_and(|boxed| boxed + 1 == rule.last);
    if ends_boxed && shape.boxes {
        let right = shape
            .ends
            .arms(Weight::Double)
            .with(sideways(Weight::Double, Weight::None));
        line.append(junction(right), Style::PLAIN);
    } else if ends_boxed {
        line.append("", Style::PLAIN);
    } else {
        let right = shape
            .ends
            .arms(Weight::Light)
            .with(sideways(weight, Weight::None));
        line.append(junction(right), Style::DIM);
    }
    line
}

fn append_edge(line: &mut Text, step: usize, beats: &[usize]) {
    if beats.contains(&step) {
        line.append(Frame::of(Weight::Double).bar(), Style::PLAIN);
    } else {
        line.append(Frame::of(Weight::Light).bar(), Style::DIM);
    }
}

/// The steps of the grid on screen: the first, the one they end before, and those that start a beat.
#[derive(Clone, Copy)]
pub struct StepSpan<'a> {
    pub first: usize,
    pub last: usize,
    pub beats: &'a [usize],
}

/// The line of step numbers, the step that sounds in the read head's light, a beat's bold.
pub fn step_numbers_line(span: StepSpan<'_>, sounding: Option<usize>, label_width: usize) -> Text {
    let StepSpan { first, last, beats } = span;
    let mut head = Text::default();
    head.append(Frame::of(Weight::Light).bar(), Style::DIM);
    head.append(&fit(labels::MSG_STEP_HEADING, label_width), Style::BOLD);
    for step in first..last {
        append_edge(&mut head, step, beats);
        let style = if Some(step) == sounding {
            Style::READ_HEAD
        } else if beats.contains(&step) {
            Style::BOLD
        } else {
            Style::PLAIN
        };
        head.append(
            &fit_aligned(&(step + 1).to_string(), CELL_WIDTH, Align::Center),
            style,
        );
    }
    head.append(Frame::of(Weight::Light).bar(), Style::DIM);
    head
}

/// A row of the rows view: its label for each line, a section's heading having no cells, each step's cells, the cursor's
/// step and line, and the steps that cannot hold a value.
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

pub fn row_lines(row: &RowLines, label_width: usize) -> Vec<Text> {
    let mut lines = Vec::new();
    for (number, label) in row.labels.iter().enumerate() {
        let mut line = Text::default();
        line.append(Frame::of(Weight::Light).bar(), Style::DIM);
        line.append(
            &fit(&format!("{SPACE}{label}"), label_width),
            row.label_kinds[number].style(),
        );
        if row.heading {
            line.append(
                &SPACE.repeat((row.last - row.first) * (CELL_WIDTH + 1)),
                Style::PLAIN,
            );
            line.append(Frame::of(Weight::Light).bar(), Style::DIM);
            lines.push(line);
            continue;
        }
        for step in row.first..row.last {
            append_edge(&mut line, step, &row.beats);
            let text = fit_aligned(
                &row.cells[step - row.first][number],
                CELL_WIDTH,
                Align::Center,
            );
            let style = if row.selected == Some((step, number)) {
                Style::REVERSE
            } else if row.blocked.contains(&step) {
                Style::DIM
            } else {
                Style::PLAIN
            };
            line.append(&text, style);
        }
        line.append(Frame::of(Weight::Light).bar(), Style::DIM);
        lines.push(line);
    }
    lines
}

/// What stands before a step of a roll's row: the divider, a note's bar or a chord's line running through, or the cursor's
/// double bar.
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

/// A cell of a roll's row: its kind, a note's mark, whether its bar is hollow, how many columns it fills, and whether the
/// cursor is on it.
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

/// A row of the piano roll: its label and how it is drawn, each step's edge and cell, the beats and the right border.
pub struct RollRow {
    pub label: String,
    pub label_kind: LabelKind,
    pub steps: Vec<(usize, Edge, RollCell)>,
    pub beats: Vec<usize>,
    pub last_edge: Edge,
}

pub fn roll_row_line(row: &RollRow, label_width: usize) -> Text {
    let mut line = Text::default();
    line.append(Frame::of(Weight::Light).bar(), Style::DIM);
    line.append(
        &fit(&format!("{SPACE}{}", row.label), label_width),
        row.label_kind.style(),
    );
    for (step, edge, cell) in &row.steps {
        match edge {
            Edge::Divider if row.beats.contains(step) => {
                line.append(Frame::of(Weight::Double).bar(), Style::PLAIN);
            }
            Edge::Divider => {
                line.append(Frame::of(Weight::Light).bar(), Style::DIM);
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
                line.append(Frame::of(Weight::Double).bar(), Style::SELECTED_EDGE);
            }
        }
        if cell.kind == CellKind::OutOfRange {
            line.append(marks::MSG_OUT_OF_RANGE_CELL, Style::DIM);
        } else {
            line.append_text(&roll_cell(cell));
        }
    }
    if row.last_edge == Edge::Cursor {
        line.append(Frame::of(Weight::Double).bar(), Style::SELECTED_EDGE);
    } else {
        line.append(Frame::of(Weight::Light).bar(), Style::DIM);
    }
    line
}

/// A cell of the roll drawn: a note's bar, hollow for a note an inversion lifts, a chord's added note's line, a blank,
/// reversed under the cursor, or the mark of a place outside the range.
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

/// The roll's top row with a light in the middle of every keyswitched step's cell.
pub fn with_keyswitch_lights(line: &Text, columns: &[usize]) -> Text {
    let mut marked = line.clone();
    for column in columns {
        let after = marked.slice(column + 1, marked.len());
        let mut before = marked.slice(0, *column);
        before.append(marks::MSG_KEYSWITCH_LIGHT, Style::KEYSWITCH_LIGHT);
        before.append_text(&after);
        marked = before;
    }
    marked
}

/// The lines with the read head down them at a column, where no note's bar stands.
pub fn with_read_head(lines: Vec<Text>, column: usize) -> Vec<Text> {
    lines
        .into_iter()
        .map(|line| {
            let here = line.char_at(column);
            if here.is_none() || here.is_some_and(|character| "█▓░▒".contains(character)) {
                return line;
            }
            let mut marked = line.slice(0, column);
            marked.append(marks::MSG_READ_HEAD, Style::READ_HEAD);
            marked.append_text(&line.slice(column + 1, line.len()));
            marked
        })
        .collect()
}
