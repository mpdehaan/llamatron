// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the step numbers and cells that the pattern editor's grids are made of, and the shapes they share: the rules,
//! the frame's sides, the lines between steps, the cursor's outline and where the line of the moment playing can be.

use std::ops::Range;

use llamatron_math::Rational;
use llamatron_model::objects::pattern::beat_steps::{BeatSteps, MeterPlace};
use llamatron_model::objects::pattern::note_settings::NoteSettings;
use llamatron_strings::{labels, marks};

use crate::drawn::{Dot, DotArea, Drawing, PlayHeadSpan, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use crate::text::Text;
use crate::theme::style_of;
use crate::{fit, Styles, SPACE};

pub const CELL_WIDTH: usize = 5;
const MARK_COLUMN: usize = CELL_WIDTH / 2;
pub const EDGE_WIDTH: usize = 1;
/// The dots of glass left clear between the cursor's frame and what its cell contains.
const FRAME_GAP_DOTS: u32 = 1;

/// How wide a grid draws its column of labels and each step's cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternGridWidths {
    pub label: usize,
    pub cell: usize,
}

impl PatternGridWidths {
    /// The widths of a grid of the Roll's cells.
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
    Dim,
    /// The row whose notes' settings the box under the grid shows.
    Chosen,
}

impl LabelKind {
    fn style(self) -> &'static str {
        match self {
            LabelKind::Plain | LabelKind::Chosen => style_of(Role::Label),
            LabelKind::Dim => Styles::DIM,
        }
    }

    fn mark(self) -> &'static str {
        match self {
            LabelKind::Chosen => marks::MSG_CHOSEN_ROW_MARK,
            LabelKind::Plain | LabelKind::Dim => SPACE,
        }
    }

    pub(crate) fn append_label(self, line: &mut Text, label: &str, width: usize) {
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

/// The cursor's frame, with clear glass just inside it, around the dots across from a left to a right and down from a
/// top to a bottom.
fn cursor_frame_around(across: (u32, u32), down: (u32, u32)) -> Vec<Primitive> {
    let mut frame = inner_edges(cell_area(across, down), Role::CursorGap);
    frame.push(cell_outline(across, down));
    frame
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

    /// The dots across a step's cell; none for a step off screen.
    fn cell_across(&self, step: usize) -> Option<(u32, u32)> {
        let left = self.cell_dot(step)?;
        Some((left, left + self.cell_dots()))
    }

    /// The cursor's frame around a step's cell; none for a step off screen.
    pub fn cursor_frame(&self, step: usize, down: (u32, u32)) -> Vec<Primitive> {
        let across = self.cell_across(step);
        across.map_or_else(Vec::new, |across| cursor_frame_around(across, down))
    }

    /// The cursor's frame around some columns from the first step on screen.
    pub fn cursor_frame_from_start(&self, width: usize, down: (u32, u32)) -> Vec<Primitive> {
        let left = self.cell_dot(self.span.first);
        left.map_or_else(Vec::new, |left| {
            cursor_frame_around((left, left + width as u32 * DOTS_ACROSS), down)
        })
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

    /// The label of the cursor's row, where the cursor is in this grid, and the number of its step, where the grid has
    /// step numbers, each between the dots it reaches down from and to; nothing for a step off screen.
    pub fn cursor_labels(
        &self,
        step: usize,
        row: Option<(u32, u32)>,
        numbers: Option<(u32, u32)>,
    ) -> Vec<Primitive> {
        let sides =
            self.line_dot(self.span.first).zip(self.cell_dot(step).and(self.line_dot(step)));
        let Some((grid_left, step_left)) = sides else { return Vec::new() };
        let lit = |(left, width): (u32, u32), (top, bottom): (u32, u32)| Primitive::Box {
            area: DotArea { left, top, width, height: bottom - top },
            role: Role::CursorLabel,
        };
        let left = column_middle(0);
        let label = row.map(|down| lit((left, grid_left - left), down));
        let number = numbers.map(|down| lit((step_left, self.step_dots()), down));
        label.into_iter().chain(number).collect()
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

/// A row of a grid of steps: its label, the text of its cell on each step on screen from the first, and whether the
/// cursor is in it.
pub struct StepGridRow {
    pub label: String,
    pub label_kind: LabelKind,
    pub cells: Vec<String>,
    pub first: usize,
    pub selected: bool,
    pub blocked: Vec<usize>,
}

/// A row's line of its label and cells, the lines at its ends and between its steps left blank for their shapes.
pub fn row_line(row: &StepGridRow, widths: PatternGridWidths) -> Text {
    let mut line = Text::plain(SPACE);
    row.label_kind.append_label(&mut line, &row.label, widths.label);
    for (step, text) in (row.first..).zip(&row.cells) {
        line.append(SPACE, Styles::PLAIN);
        let style = if row.blocked.contains(&step) { Styles::DIM } else { Styles::PLAIN };
        line.append_cell(text, widths.cell, style);
    }
    line.append(SPACE, Styles::PLAIN);
    line
}

/// What stands before a cell of the piano roll: the line at the left of its step, or a note that covers it, drawn as
/// the note's box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellEdge {
    Divider,
    Covered,
}

/// What is on a cell of a row: a note of the row, a note whose chord's root is moved or left out, one of a chord's other
/// notes, or nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellKind {
    Note,
    Hollow,
    Ghost,
    Empty,
}

impl CellKind {
    /// The role of the bar a note of this kind is drawn as; none for a cell without a note.
    pub fn note_role(self) -> Option<Role> {
        match self {
            CellKind::Note => Some(Role::Note),
            CellKind::Hollow => Some(Role::HollowNote),
            CellKind::Ghost => Some(Role::ChordNote),
            CellKind::Empty => None,
        }
    }
}

/// The note that covers a cell of the piano roll: the step it starts on, what its bar tells of its settings, and
/// whether its ratchet repeats in its first step alone, as it does where ties make the note long.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CoveringNote {
    pub start: usize,
    pub settings: NoteSettings,
    pub repeats_in_first_step: bool,
}

/// A cell of a row: what it contains, the mark on a note's first cell, the note on it, how much of the cell the note
/// fills, as a count of `CELL_DOTS` whatever the width the grid draws its cells at, and whether the cursor is on it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RollCell {
    pub kind: CellKind,
    pub mark: Option<String>,
    pub note: Option<CoveringNote>,
    pub dots: u32,
    pub selected: bool,
}

/// The dots across a whole cell of the piano roll.
pub const CELL_DOTS: u32 = CELL_WIDTH as u32 * DOTS_ACROSS;

impl RollCell {
    /// A whole cell of a kind, with no note, mark or cursor.
    pub fn of(kind: CellKind) -> RollCell {
        RollCell { kind, mark: None, note: None, dots: CELL_DOTS, selected: false }
    }

    /// The column in the cell its mark is at: the middle, or the last column the note fills where it ends sooner.
    pub fn mark_column(&self) -> usize {
        let filled = (self.dots / DOTS_ACROSS) as usize;
        MARK_COLUMN.min(filled.saturating_sub(1))
    }
}

/// A row of a grid of notes, by its number: a pitch, or a kit's drum counted from the lowest.
pub struct RollRow {
    pub row: i64,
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

/// A row of notes as text: its label and the marks on notes, the lines between its steps and the notes themselves drawn
/// as shapes over it.
pub fn roll_row_line(row: &RollRow, widths: PatternGridWidths) -> Text {
    let mut line = Text::plain(SPACE);
    row.label_kind.append_label(&mut line, &row.label, widths.label);
    for (_, _, cell) in &row.steps {
        line.append(SPACE, Styles::PLAIN);
        let before_mark = cell.mark.as_ref().map_or(0, |_| cell.mark_column());
        let mark = cell.mark.as_deref().unwrap_or_default();
        let shown = format!("{}{mark}", SPACE.repeat(before_mark));
        line.append(&fit(&shown, widths.cell), Styles::PLAIN);
    }
    line.append(SPACE, Styles::PLAIN);
    line
}
