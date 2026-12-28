// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the step numbers and cells that the pattern editor's grids are made of, and the shapes they share: the rules,
//! the frame's sides, the lines between steps, the cursor's outline and where the line of the moment playing can
//! stand.

use std::ops::Range;

use llamatron_math::Rational;
use llamatron_model::objects::pattern::beat_steps::{BeatSteps, MeterPlace};
use llamatron_strings::{labels, marks};

use crate::drawn::{
    Dot, DotArea, Drawing, PlayHeadSpan, Primitive, Role, ScrolledRows, DOTS_ACROSS, DOTS_DOWN,
};
use crate::text::Text;
use crate::theme::style_of;
use crate::vertical_gauge::GaugeFill;
use crate::{fit, Styles, SPACE};

pub const CELL_WIDTH: usize = 5;
pub const MARK_COLUMN: usize = CELL_WIDTH / 2;
pub const EDGE_WIDTH: usize = 1;
/// The dots of glass left clear between the cursor's frame and what its cell holds.
const FRAME_GAP_DOTS: u32 = 1;
/// The dots a box filling a cell stands short of its line's top and its foot.
const BOX_MARGIN_DOTS: u32 = 1;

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

    /// The characters across a step: its cell and the line at its left.
    pub fn step_width(self) -> usize {
        self.cell + EDGE_WIDTH
    }

    /// Where a step's cell starts, in a grid whose first step on screen is `first`.
    pub fn cell_column(self, first: usize, step: usize) -> Option<usize> {
        let steps_before = step.checked_sub(first)?;
        Some(EDGE_WIDTH + self.label + steps_before * self.step_width() + EDGE_WIDTH)
    }

    /// How many steps fit across a width, at least one.
    pub fn steps_across(self, width: usize) -> usize {
        let edges_and_label = EDGE_WIDTH + self.label + EDGE_WIDTH;
        (width.saturating_sub(edges_and_label) / self.step_width()).max(1)
    }
}

/// A rule across a grid: the frame's top and bottom, the rule under its step numbers, or a rule between its rows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuledLineKind {
    Top,
    Inner,
    Bottom,
    Heading,
}

impl RuledLineKind {
    /// The role of the rule's line: the frame's for the frame and the rule under the step numbers, else a grid line.
    pub(crate) fn role(self) -> Role {
        match self {
            RuledLineKind::Top | RuledLineKind::Bottom | RuledLineKind::Heading => Role::GridFrame,
            RuledLineKind::Inner => Role::GridLine,
        }
    }

    /// The lines a rule takes in a grid of steps: the frame's top one of its own, and any other none, since it is where
    /// one row ends and the next starts, so that every row is as tall as any other.
    pub(crate) fn height(self) -> usize {
        usize::from(self == RuledLineKind::Top)
    }

    /// The dot down a grid of steps draws a rule at, the rule placed at a line: the frame's top through the middle of its
    /// line, any other along the line's top.
    pub(crate) fn dot_down(self, line: u32) -> u32 {
        match self {
            RuledLineKind::Top => line_middle(line),
            _ => line * DOTS_DOWN,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LabelKind {
    Plain,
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
            LabelKind::Plain => style_of(Role::Label),
            LabelKind::Cursor | LabelKind::Chosen => style_of(Role::Cursor),
            LabelKind::Reversed => Styles::REVERSE,
            LabelKind::Dim => Styles::DIM,
        }
    }

    fn mark(self) -> &'static str {
        match self {
            LabelKind::Cursor => marks::MSG_ROW_CURSOR_MARK,
            LabelKind::Chosen => marks::MSG_CHOSEN_ROW_MARK,
            LabelKind::Plain | LabelKind::Reversed | LabelKind::Dim => SPACE,
        }
    }

    fn append_label(self, line: &mut Text, label: &str, width: usize) {
        line.append(&fit(&format!("{}{label}", self.mark()), width), self.style());
    }
}

/// What the line at the left of a step is, by the largest part of the meter the step starts: a bar line, a group's, a
/// beat's, or a step line between any other two steps.
pub fn step_line_role(beats: &BeatSteps, step: usize) -> Role {
    match beats.place(step) {
        MeterPlace::Bar => Role::BarLine,
        MeterPlace::Group => Role::GroupLine,
        MeterPlace::Beat => Role::BeatLine,
        MeterPlace::Step => Role::StepLine,
    }
}

/// Half the line between two cells, in dots, which the cursor's outline reaches into on each side.
pub const HALF_EDGE_DOTS: u32 = EDGE_WIDTH as u32 * DOTS_ACROSS / 2;

/// The dot across through the middle of a column.
pub fn column_middle(column: usize) -> u32 {
    column as u32 * DOTS_ACROSS + DOTS_ACROSS / 2
}

/// The dot down through the middle of a line.
pub fn line_middle(line: u32) -> u32 {
    line * DOTS_DOWN + DOTS_DOWN / 2
}

/// The dots a row drawn at a line reaches down from and to.
pub(crate) fn row_down(line: u32) -> (u32, u32) {
    (line * DOTS_DOWN, (line + 1) * DOTS_DOWN)
}

/// The dot down through the middle of the line of a grid's rule of a kind, among its rules on their lines.
fn rule_middle(rules: &[(u32, RuledLineKind)], wanted: RuledLineKind) -> Option<u32> {
    rules.iter().find(|(_, kind)| *kind == wanted).map(|(line, _)| line_middle(*line))
}

/// The dots a cell on a line of a grid reaches down from and to: the rules over and under it, and where a line next to it
/// is no rule, the line's own edge.
pub fn cell_down(line: u32, is_rule: impl Fn(u32) -> bool) -> (u32, u32) {
    let over = line.checked_sub(1).filter(|over| is_rule(*over));
    let under = Some(line + 1).filter(|under| is_rule(*under));
    let top = over.map_or(line * DOTS_DOWN, line_middle);
    (top, under.map_or((line + 1) * DOTS_DOWN, line_middle))
}

/// The area of a cell between the dots across from a left to a right and down from a top to a bottom, and into the lines
/// between cells beside it, as far as the drawing's left edge.
fn cell_area((left, right): (u32, u32), (top, bottom): (u32, u32)) -> DotArea {
    let outer_left = left.saturating_sub(HALF_EDGE_DOTS);
    let width = right + HALF_EDGE_DOTS - outer_left;
    DotArea { left: outer_left, top, width, height: bottom - top }
}

/// The cursor's outline on a line of a grid, around the dots across from a left to a right.
pub fn outline(across: (u32, u32), line: u32) -> Primitive {
    cell_outline(across, (line * DOTS_DOWN, (line + 1) * DOTS_DOWN))
}

/// The cursor's outline as a cell's own four sides, around the dots across from a left to a right and down from a top to
/// a bottom.
pub fn cell_outline(across: (u32, u32), down: (u32, u32)) -> Primitive {
    Primitive::Box { area: cell_area(across, down), role: Role::Cursor }
}

/// The spans down from a dot to a dot that leave out each of some spans, given in order from the top.
pub fn spans_around((from, to): (u32, u32), left_out: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let tops = std::iter::once(from).chain(left_out.iter().map(|(_, bottom)| *bottom));
    let ends = left_out.iter().map(|(top, _)| *top).chain(std::iter::once(to));
    tops.zip(ends).filter(|(top, end)| end > top).collect()
}

/// The boxes of a role along the inside of an area's four edges, a dot thick.
fn inner_edges(area: DotArea, role: Role) -> Vec<Primitive> {
    let DotArea { left, top, width, height } = area;
    let across = DotArea { height: FRAME_GAP_DOTS, ..area };
    let down = DotArea {
        top: top + FRAME_GAP_DOTS,
        width: FRAME_GAP_DOTS,
        height: height - 2 * FRAME_GAP_DOTS,
        ..area
    };
    let edges = [
        across,
        DotArea { top: top + height - FRAME_GAP_DOTS, ..across },
        down,
        DotArea { left: left + width - FRAME_GAP_DOTS, ..down },
    ];
    edges.into_iter().map(|area| Primitive::Box { area, role }).collect()
}

/// A frame through the middles of the cells at its corners, from a left column to a right one and a top line to a
/// bottom one.
pub fn frame((left, right): (usize, usize), (top, bottom): (u32, u32)) -> Primitive {
    let (left, top) = (column_middle(left), line_middle(top));
    let area = DotArea {
        left,
        top,
        width: column_middle(right) - left,
        height: line_middle(bottom) - top,
    };
    Primitive::Box { area, role: Role::GridFrame }
}

/// A grid's frame from its rules on their lines and the dots across its bars are at, left to right: each rule across
/// from the first bar to the last, and down from the top rule to the bottom one, the first and last bars as its sides
/// and the rest as the lines between its cells.
pub fn ruled_frame(rules: &[(u32, RuledLineKind)], bars: &[u32]) -> Vec<Primitive> {
    let (Some(&left), Some(&right)) = (bars.first(), bars.last()) else { return Vec::new() };
    let across = rules.iter().map(|(line, kind)| {
        let y = line_middle(*line);
        let (from, to) = (Dot { x: left, y }, Dot { x: right, y });
        Primitive::Line { from, to, role: kind.role() }
    });
    let mut primitives: Vec<Primitive> = across.collect();
    let top = rule_middle(rules, RuledLineKind::Top);
    let bottom = rule_middle(rules, RuledLineKind::Bottom);
    let (Some(top), Some(bottom)) = (top, bottom) else { return primitives };
    let inner = bars[1..bars.len() - 1].iter().map(|bar| (*bar, Role::GridLine));
    let sides = [(left, Role::GridFrame), (right, Role::GridFrame)];
    let down = sides.into_iter().chain(inner).map(|(x, role)| Primitive::Line {
        from: Dot { x, y: top },
        to: Dot { x, y: bottom },
        role,
    });
    primitives.extend(down);
    primitives
}

#[derive(Clone, Copy)]
pub struct StepSpan<'a> {
    pub first: usize,
    pub last: usize,
    pub beats: &'a BeatSteps,
}

/// Where a grid's steps stand across: the steps on screen with their beats and the widths of its labels and cells; and
/// the shapes every grid of steps draws from them, in dots.
#[derive(Clone, Copy)]
pub struct StepColumns<'a> {
    pub span: StepSpan<'a>,
    pub widths: PatternGridWidths,
}

impl StepColumns<'_> {
    /// Where a step's cell starts; none for a step off screen.
    pub fn cell_column(&self, step: usize) -> Option<usize> {
        if !(self.span.first..self.span.last).contains(&step) {
            return None;
        }
        self.widths.cell_column(self.span.first, step)
    }

    /// The dot across where a step's cell starts.
    pub fn cell_dot(&self, step: usize) -> Option<u32> {
        Some(self.cell_column(step)? as u32 * DOTS_ACROSS)
    }

    /// The dots across a whole cell.
    pub fn cell_dots(&self) -> u32 {
        self.widths.cell as u32 * DOTS_ACROSS
    }

    /// The column of the grid's right edge, the frame's last column.
    pub fn right_column(&self) -> usize {
        self.cell_column(self.span.last - 1).map_or(0, |left| left + self.widths.cell)
    }

    /// A line across the grid, from the frame's left side to its right, at a dot down.
    pub fn across(&self, y: u32, role: Role) -> Primitive {
        let (from, to) =
            (Dot { x: column_middle(0), y }, Dot { x: column_middle(self.right_column()), y });
        Primitive::Line { from, to, role }
    }

    /// The rules, each at its dot down, and the frame's sides down the lines of a drawing from a line to before a line:
    /// from the top rule, or the first line's top where the frame continues above, to the last line's foot.
    pub fn add_frame(
        &self,
        drawing: &mut Drawing,
        rules: &[(u32, RuledLineKind)],
        (start, end): (u32, u32),
    ) {
        let frame_top = rules.iter().find(|(_, kind)| *kind == RuledLineKind::Top);
        let top = frame_top.map_or(start * DOTS_DOWN, |(down, _)| *down);
        let bottom = end * DOTS_DOWN;
        let across = rules.iter().map(|(down, kind)| self.across(*down, kind.role()));
        drawing.primitives.extend(across);
        if bottom <= top {
            return;
        }
        for x in [column_middle(0), column_middle(self.right_column())] {
            let (from, to) = (Dot { x, y: top }, Dot { x, y: bottom });
            drawing.primitives.push(Primitive::Line { from, to, role: Role::GridFrame });
        }
    }

    /// The line at the left of a step, down from a dot to a dot, in the role its beat gives it.
    pub fn step_line(&self, step: usize, (top, bottom): (u32, u32)) -> Option<Primitive> {
        let x = self.line_dot(step)?;
        let (from, to) = (Dot { x, y: top }, Dot { x, y: bottom });
        Some(Primitive::Line { from, to, role: step_line_role(self.span.beats, step) })
    }

    /// A box of a role filling a step's cell on a line, a dot short of the line's top and foot, so that boxes on lines
    /// next to each other stand apart; none for a step off screen.
    pub fn cell_box(&self, step: usize, line: u32, role: Role) -> Option<Primitive> {
        let area = DotArea {
            left: self.cell_dot(step)?,
            top: line * DOTS_DOWN + BOX_MARGIN_DOTS,
            width: self.cell_dots(),
            height: DOTS_DOWN - 2 * BOX_MARGIN_DOTS,
        };
        Some(Primitive::Box { area, role })
    }

    /// The dots across a step's cell; none for a step off screen.
    fn cell_across(&self, step: usize) -> Option<(u32, u32)> {
        let left = self.cell_dot(step)?;
        Some((left, left + self.cell_dots()))
    }

    /// The cursor's frame around a step's cell, down from a dot to a dot, over the glass left clear just inside it;
    /// nothing for a step off screen.
    pub fn cursor_frame(&self, step: usize, down: (u32, u32)) -> Vec<Primitive> {
        let gap = self.cell_across(step).map(|across| cell_area(across, down));
        let gap = gap.into_iter().flat_map(|area| inner_edges(area, Role::CursorGap));
        gap.chain(self.cursor_outline(step, down)).collect()
    }

    /// The cursor's frame alone, around a step's cell, down from a dot to a dot; none for a step off screen.
    pub fn cursor_outline(&self, step: usize, down: (u32, u32)) -> Option<Primitive> {
        Some(cell_outline(self.cell_across(step)?, down))
    }

    /// A box of a role across the whole grid, its labels included, down from a dot to a dot.
    pub fn row_box(&self, (top, bottom): (u32, u32), role: Role) -> Primitive {
        let left = column_middle(0);
        let area = DotArea {
            left,
            top,
            width: column_middle(self.right_column()) - left,
            height: bottom - top,
        };
        Primitive::Box { area, role }
    }

    /// The label of the row the cursor is on, down from a dot to a dot, and the number of its step, down from another to
    /// another, each lit from line to line; nothing for a step off screen.
    pub fn cursor_labels(
        &self,
        step: usize,
        (row_top, row_bottom): (u32, u32),
        (numbers_top, numbers_bottom): (u32, u32),
    ) -> Vec<Primitive> {
        let sides =
            self.line_dot(self.span.first).zip(self.cell_dot(step).and(self.line_dot(step)));
        let Some((grid_left, step_left)) = sides else { return Vec::new() };
        let left = column_middle(0);
        let label =
            DotArea { left, top: row_top, width: grid_left - left, height: row_bottom - row_top };
        let number = DotArea {
            left: step_left,
            top: numbers_top,
            width: self.step_dots(),
            height: numbers_bottom - numbers_top,
        };
        [label, number].map(|area| Primitive::Box { area, role: Role::CursorLabel }).into()
    }

    /// The cursor's step's column lit down from a dot to a dot, and the row of the grid the cursor is on, where it is in
    /// this grid, lit whole between the dots its cells reach down from and to, the column broken there so that no dot is
    /// lit twice; nothing for a step off screen.
    pub fn cursor_lines(
        &self,
        step: usize,
        row: Option<(u32, u32)>,
        span: (u32, u32),
    ) -> Vec<Primitive> {
        let Some(left) = self.cell_dot(step).and(self.line_dot(step)) else { return Vec::new() };
        let column = spans_around(span, row.as_slice()).into_iter().map(|(top, end)| {
            let area = DotArea { left, top, width: self.step_dots(), height: end - top };
            Primitive::Box { area, role: Role::CursorLine }
        });
        let row = row.map(|down| self.row_box(down, Role::CursorLine));
        column.chain(row).collect()
    }

    /// The dot across of the line at the left of a step, the step after the last on screen's at the grid's right edge;
    /// none for a step off screen.
    pub fn line_dot(&self, step: usize) -> Option<u32> {
        if !(self.span.first..=self.span.last).contains(&step) {
            return None;
        }
        Some(column_middle(self.widths.cell_column(self.span.first, step)? - EDGE_WIDTH))
    }

    /// The dots across from one moment to another, in steps, as far as they are on screen; none where neither is.
    pub fn dots_between(&self, moments: &Range<Rational>) -> Option<Range<u32>> {
        let on_screen = |moment: Rational| {
            let (first, last) = (self.span.first as i128, self.span.last as i128);
            moment.clamp(Rational::whole(first), Rational::whole(last)) - Rational::whole(first)
        };
        let left = self.line_dot(self.span.first)?;
        let dot = |moment| {
            let across = on_screen(moment) * Rational::whole(self.step_dots().into());
            left + across.round() as u32
        };
        let dots = dot(moments.start)..dot(moments.end);
        (dots.start < dots.end).then_some(dots)
    }

    /// The steps whose lines at their left a grid draws: each on screen, and the one after the last, at its right edge.
    pub fn line_steps(&self) -> std::ops::RangeInclusive<usize> {
        self.span.first..=self.span.last
    }

    /// The dots across a step, from the line at its left to the line at its right.
    pub fn step_dots(&self) -> u32 {
        self.widths.step_width() as u32 * DOTS_ACROSS
    }

    /// Where the line of the moment playing can stand, down the rows from a line to a line.
    pub fn play_head_span(&self, (top, bottom): (u32, u32)) -> Option<PlayHeadSpan> {
        let left = (self.cell_column(self.span.first)? - EDGE_WIDTH) as u32 * DOTS_ACROSS;
        Some(PlayHeadSpan {
            first_step: self.span.first as u32,
            last_step: self.span.last as u32,
            left,
            width: (self.span.last - self.span.first) as u32 * self.step_dots(),
            top: top * DOTS_DOWN,
            bottom: (bottom + 1) * DOTS_DOWN,
        })
    }

    /// The rows on screen of a grid whose rows scroll by themselves, a line each from a line of the drawing: those of a
    /// range of a count of rows.
    pub fn scrolled_rows(&self, top: u32, shown: Range<usize>, count: usize) -> ScrolledRows {
        ScrolledRows {
            first: shown.start as u32,
            shown: shown.len() as u32,
            count: count as u32,
            top: top * DOTS_DOWN,
            bottom: (top + shown.len() as u32) * DOTS_DOWN,
            right: column_middle(self.right_column()),
        }
    }
}

/// The start of a line over a grid's cells: the name of what the line shows, in the column of the rows' labels.
pub fn heading_label(label: &str, widths: PatternGridWidths) -> Text {
    let mut line = Text::plain(SPACE);
    line.append(&fit(label, widths.label), Styles::BOLD);
    line
}

/// The line of a grid's step numbers, those that start a beat heavier than the others, the lines at its ends and between
/// its steps left blank for their shapes.
pub fn step_numbers_line(span: StepSpan<'_>, widths: PatternGridWidths) -> Text {
    let StepSpan { first, last, beats } = span;
    let mut line = heading_label(labels::MSG_STEP_HEADING, widths);
    for step in first..last {
        line.append(SPACE, Styles::PLAIN);
        let style = if matches!(beats.place(step), MeterPlace::Bar | MeterPlace::Group) {
            Styles::BEAT_NUMBER
        } else {
            Styles::OVER_STEPS
        };
        line.append_cell(&(step + 1).to_string(), widths.cell, style);
    }
    line.append(SPACE, Styles::PLAIN);
    line
}

pub struct RowLines {
    pub labels: Vec<String>,
    pub label_kinds: Vec<LabelKind>,
    pub heading: bool,
    pub cells: Vec<Vec<String>>,
    pub first: usize,
    pub last: usize,
    pub selected: Option<usize>,
    pub blocked: Vec<usize>,
    /// The steps whose cells show the value their track or song gives, having none of their own.
    pub inherited: Vec<usize>,
    /// How much of each of the row's lines, from the top, each step's gauge bar fills; none on a row with no gauge. The
    /// rule under the gauge is where its last line ends.
    pub gauge: Vec<Vec<GaugeFill>>,
    /// The steps whose cells on the row's first line a box fills, each with the box's role, such as a kit's hits.
    pub filled: Vec<(usize, Role)>,
}

impl RowLines {
    /// The dot down of the rule under the row's gauge, the row drawn from a line; none on a row with no gauge.
    pub fn gauge_rule(&self, top: u32) -> Option<u32> {
        self.gauge.first().map(|fills| (top + fills.len() as u32) * DOTS_DOWN)
    }
}

/// A row's lines of labels and cells, the lines at its ends and between its steps left blank for their shapes; a
/// heading's line its label alone.
pub fn row_lines(row: &RowLines, widths: PatternGridWidths) -> Vec<Text> {
    let mut lines = Vec::new();
    for (line_index, label) in row.labels.iter().enumerate() {
        let mut line = Text::plain(SPACE);
        row.label_kinds[line_index].append_label(&mut line, label, widths.label);
        if row.heading {
            line.append(&SPACE.repeat((row.last - row.first) * (widths.cell + 1)), Styles::PLAIN);
            line.append(SPACE, Styles::PLAIN);
            lines.push(line);
            continue;
        }
        for step in row.first..row.last {
            line.append(SPACE, Styles::PLAIN);
            let text = &row.cells[step - row.first][line_index];
            let style = if row.blocked.contains(&step) {
                Styles::DIM
            } else if row.inherited.contains(&step) {
                style_of(Role::Inherited)
            } else {
                Styles::PLAIN
            };
            line.append_cell(text, widths.cell, style);
        }
        line.append(SPACE, Styles::PLAIN);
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
    /// Whether the row is of a drum voice's roll, outside the octave its drum is played in.
    pub is_outside_drum_octave: bool,
    /// The steps over which its pitch is a note of the chord under the pattern, each chord's by themselves.
    pub chord_steps: Vec<Range<usize>>,
    /// The parts of the row, in steps, that notes of a pattern compared with this one are seen on.
    pub compared: Vec<Range<Rational>>,
}

impl RollRow {
    /// The step on screen of the row's cell the cursor is on; none where it is on another row.
    pub fn cursor_step(&self) -> Option<usize> {
        self.steps.iter().find(|(_, _, cell)| cell.selected).map(|(step, _, _)| *step)
    }

    /// Whether a note is drawn in the row's cell on a step: one of the pattern's, or of the one compared.
    pub fn has_note_at(&self, step: usize) -> bool {
        let (start, end) = (Rational::whole(step as i128), Rational::whole(step as i128 + 1));
        let is_in_cell = |note: &Range<Rational>| note.start < end && start < note.end;
        let cell = self.steps.iter().find(|(each, _, _)| *each == step).map(|(_, _, cell)| cell);
        cell.is_some_and(|cell| cell.kind.note_role().is_some())
            || self.compared.iter().any(is_in_cell)
    }

    /// Whether a note covers the line at the left of a step on the row: one of the pattern's, or of the one compared.
    pub fn covers_line(&self, step: usize) -> bool {
        let at = Rational::whole(step as i128);
        let is_inside = |note: &Range<Rational>| note.start < at && at < note.end;
        self.edge_at(step) == Some(CellEdge::Covered) || self.compared.iter().any(is_inside)
    }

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
