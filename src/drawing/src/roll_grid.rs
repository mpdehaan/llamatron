// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the pattern editor's piano roll: its rules, step numbers and rows as text, and its notes, cursor, the glow
//! under the step sounding and where the play head can stand as shapes over the text.

use llamatron_model::objects::pattern::beat_steps::BeatSteps;

use crate::drawn::{
    Dot, DotArea, Drawing, PlayHeadSpan, Primitive, Role, RoleRun, DOTS_ACROSS, DOTS_DOWN,
};
use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::pattern_grid::{
    roll_row_line, step_line_role, step_numbers_line, with_keyswitch_lights, CellEdge, CellKind,
    EdgeDrawing, PatternGridWidths, RollRow, RuledLineKind, StepSpan, CELL_DOTS, CELL_WIDTH,
    EDGE_WIDTH, MARK_COLUMN,
};
use crate::text::{cell_width, Text};
use crate::SPACE;

/// The dots a note's box leaves blank above and below it in its row, so that the notes of two rows stand apart.
const NOTE_INSET_DOTS: u32 = 1;
/// Half the line between two cells, in dots, which the cursor's outline and the glow reach into on each side.
const HALF_EDGE_DOTS: u32 = EDGE_WIDTH as u32 * DOTS_ACROSS / 2;
/// The height of the cursor's grip, a short bar across the outline's right edge from the note's end through the line
/// after it, half a row high so that it stands out from the outline.
const GRIP_HEIGHT_DOTS: u32 = DOTS_DOWN / 2;

/// A note as it stands on a row on screen: the step it starts on, its first and last steps on screen, the dots across
/// from its left to its right, and the role of its box.
struct RollNoteBox {
    start: usize,
    first: usize,
    last: usize,
    left: u32,
    right: u32,
    role: Role,
}

/// Where the grid's rules stand, in dots: the middles of its first and last columns, across, and of the lines of its
/// top rule, the rule under its step numbers and its bottom rule, down.
struct RuleDots {
    left: u32,
    right: u32,
    top: u32,
    heading: u32,
    bottom: u32,
}

impl RuleDots {
    fn frame(&self) -> Primitive {
        let (left, top) = (self.left, self.top);
        let area = DotArea { left, top, width: self.right - left, height: self.bottom - top };
        Primitive::Box { area, role: Role::GridFrame }
    }

    /// A line across the grid at a dot down.
    fn across(&self, y: u32, role: Role) -> Primitive {
        Primitive::Line { from: Dot { x: self.left, y }, to: Dot { x: self.right, y }, role }
    }
}

/// The dot across through the middle of a column.
fn column_middle(column: usize) -> u32 {
    column as u32 * DOTS_ACROSS + DOTS_ACROSS / 2
}

/// The dot down through the middle of a line.
fn line_middle(line: u32) -> u32 {
    line * DOTS_DOWN + DOTS_DOWN / 2
}

/// The spans down from a dot to a dot that leave out each of some lines, given in order from the top.
fn spans_around(from: u32, to: u32, lines: &[u32]) -> Vec<(u32, u32)> {
    let mut spans = Vec::new();
    let mut start = from;
    for line in lines {
        let gap = line * DOTS_DOWN;
        if gap > start {
            spans.push((start, gap));
        }
        start = gap + DOTS_DOWN;
    }
    spans.push((start, to));
    spans
}

/// A line of the piano roll: a rule, drawn as a shape over a blank line; the step numbers; or a pitch's row.
pub enum RollPart {
    Rule(RuledLineKind),
    StepNumbers,
    Pitch(RollRow),
}

/// `first` to `last` are the steps on screen.
pub struct RollGrid {
    pub parts: Vec<RollPart>,
    pub first: usize,
    pub last: usize,
    pub beats: BeatSteps,
    pub sounding: Option<usize>,
    pub keyswitched: Vec<usize>,
    pub label_width: usize,
}

/// Where on a note's cell a character of the roll is: on its body, or on its right edge (its last column or the divider
/// after it), which a note's length is dragged by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollGrip {
    Body,
    RightEdge,
}

/// The cell of the piano roll drawn under a character: its pitch, its step, and where on the cell the character is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollSpot {
    pub pitch: i64,
    pub step: usize,
    pub grip: RollGrip,
}

impl RollGrid {
    /// The cell drawn at a line of the grid, from its top, and a column, from its left; none on a rule, the step
    /// numbers or a label. The divider after a cell counts as that cell's right edge.
    pub fn cell_at(&self, line: usize, column: usize) -> Option<RollSpot> {
        let RollPart::Pitch(row) = self.parts.get(line)? else { return None };
        let spans = |step: &usize| {
            self.cell_column(*step).is_some_and(|left| (left..=left + CELL_WIDTH).contains(&column))
        };
        let step = (self.first..self.last).find(spans)?;
        let last_column = self.cell_column(step)? + CELL_WIDTH - 1;
        let grip = if column >= last_column { RollGrip::RightEdge } else { RollGrip::Body };
        Some(RollSpot { pitch: row.pitch, step, grip })
    }

    fn cell_column(&self, step: usize) -> Option<usize> {
        if !(self.first..self.last).contains(&step) {
            return None;
        }
        PatternGridWidths::with_label(self.label_width).cell_column(self.first, step)
    }

    fn mark_column(&self, step: usize) -> Option<usize> {
        Some(self.cell_column(step)? + MARK_COLUMN)
    }

    /// The dot across where a step's cell starts on screen.
    fn cell_dot(&self, step: usize) -> Option<u32> {
        Some(self.cell_column(step)? as u32 * DOTS_ACROSS)
    }

    /// The column of the grid's right edge, the frame's last column.
    fn right_column(&self) -> usize {
        self.cell_column(self.last - 1).map_or(0, |left| left + CELL_WIDTH)
    }

    fn part_line(&self, part: &RollPart) -> Text {
        match part {
            RollPart::Rule(_) => Text::plain(&SPACE.repeat(self.right_column() + 1)),
            RollPart::StepNumbers => {
                let span = StepSpan { first: self.first, last: self.last, beats: &self.beats };
                let widths = PatternGridWidths::with_label(self.label_width);
                step_numbers_line(span, self.sounding, widths, EdgeDrawing::Shapes)
            }
            RollPart::Pitch(row) => roll_row_line(row, self.label_width),
        }
    }

    /// The notes of a row drawn at a line as boxes, each as long as it sounds on screen, and the role of each mark
    /// standing on a solid note.
    fn add_notes(&self, drawing: &mut Drawing, line: u32, row: &RollRow) {
        for note in self.notes_of(row) {
            let area = DotArea {
                left: note.left,
                top: line * DOTS_DOWN + NOTE_INSET_DOTS,
                width: note.right - note.left,
                height: DOTS_DOWN - 2 * NOTE_INSET_DOTS,
            };
            drawing.primitives.push(Primitive::Box { area, role: note.role });
        }
        for (step, _, cell) in &row.steps {
            let (Some(mark), CellKind::Note) = (&cell.mark, cell.kind) else { continue };
            let Some(column) = self.cell_column(*step) else { continue };
            let column = (column + cell.mark_column()) as u32;
            let width = cell_width(mark) as u32;
            drawing.runs.push(RoleRun { line, column, width, role: Role::OnNote });
        }
    }

    /// The notes on a row as they stand on screen: each run of cells one note covers, from its first cell's left to
    /// as far as it sounds in its last.
    fn notes_of(&self, row: &RollRow) -> Vec<RollNoteBox> {
        let mut notes: Vec<RollNoteBox> = Vec::new();
        for (step, _, cell) in &row.steps {
            let (Some(role), Some(start)) = (cell.kind.note_role(), cell.start) else { continue };
            let Some(left) = self.cell_dot(*step) else { continue };
            let right = left + cell.dots;
            match notes.last_mut() {
                Some(note) if note.start == start && note.role == role => {
                    note.right = right;
                    note.last = *step;
                }
                _ => {
                    notes.push(RollNoteBox { start, first: *step, last: *step, left, right, role });
                }
            }
        }
        notes
    }

    /// The cursor's outline on its row drawn at a line: around the note it is on, with the grip on the note's right
    /// edge, else around its cell.
    fn add_cursor(&self, drawing: &mut Drawing, line: u32, row: &RollRow) {
        let Some((step, _, _)) = row.steps.iter().find(|(_, _, cell)| cell.selected) else {
            return;
        };
        let note =
            self.notes_of(row).into_iter().find(|note| (note.first..=note.last).contains(step));
        let Some(left) = self.cell_dot(*step) else { return };
        let (left, right) =
            note.as_ref().map_or((left, left + CELL_DOTS), |note| (note.left, note.right));
        let top = line * DOTS_DOWN;
        let area = DotArea {
            left: left - HALF_EDGE_DOTS,
            top,
            width: right - left + 2 * HALF_EDGE_DOTS,
            height: DOTS_DOWN,
        };
        drawing.primitives.push(Primitive::Box { area, role: Role::Cursor });
        if note.is_some() {
            let area = DotArea {
                left: right,
                top: top + (DOTS_DOWN - GRIP_HEIGHT_DOTS) / 2,
                width: 2 * HALF_EDGE_DOTS,
                height: GRIP_HEIGHT_DOTS,
            };
            drawing.primitives.push(Primitive::Box { area, role: Role::CursorGrip });
        }
    }

    /// Where the line of the moment playing can stand, down the pitch rows from a line to a line.
    fn play_head_span(&self, (top, bottom): (u32, u32)) -> Option<PlayHeadSpan> {
        let left = (self.cell_column(self.first)? - EDGE_WIDTH) as u32 * DOTS_ACROSS;
        Some(PlayHeadSpan {
            first_step: self.first as u32,
            last_step: self.last as u32,
            left,
            step_width: (CELL_WIDTH + EDGE_WIDTH) as u32 * DOTS_ACROSS,
            top: top * DOTS_DOWN,
            bottom: (bottom + 1) * DOTS_DOWN,
        })
    }

    /// The glow under the step sounding, down the pitch rows from a line to a line.
    fn add_glow(&self, drawing: &mut Drawing, (top, bottom): (u32, u32)) {
        let Some(left) = self.sounding.and_then(|step| self.cell_dot(step)) else { return };
        let area = DotArea {
            left: left - HALF_EDGE_DOTS,
            top: top * DOTS_DOWN,
            width: CELL_DOTS + 2 * HALF_EDGE_DOTS,
            height: (bottom + 1 - top) * DOTS_DOWN,
        };
        drawing.primitives.push(Primitive::Box { area, role: Role::Playing });
    }

    /// Where the rules stand from a line of a drawing; none in a grid without its rules.
    fn rule_dots(&self, top: u32) -> Option<RuleDots> {
        let rule_middle = |wanted: RuledLineKind| {
            (top..).zip(&self.parts).find_map(|(line, part)| match part {
                RollPart::Rule(kind) if *kind == wanted => Some(line_middle(line)),
                _ => None,
            })
        };
        Some(RuleDots {
            left: column_middle(0),
            right: column_middle(self.right_column()),
            top: rule_middle(RuledLineKind::Top)?,
            heading: rule_middle(RuledLineKind::Heading)?,
            bottom: rule_middle(RuledLineKind::Bottom)?,
        })
    }

    /// The line at the left of each step, from the top rule to the bottom one, broken across each row on which a note
    /// covers it.
    fn add_step_lines(&self, drawing: &mut Drawing, dots: &RuleDots, rows: &[(u32, &RollRow)]) {
        for step in self.first..self.last {
            let Some(column) = self.cell_column(step) else { continue };
            let x = column_middle(column - EDGE_WIDTH);
            let role = step_line_role(&self.beats, step);
            let is_covered = |row: &RollRow| row.edge_at(step) == Some(CellEdge::Covered);
            let covered: Vec<u32> =
                rows.iter().filter(|(_, row)| is_covered(row)).map(|(line, _)| *line).collect();
            for (from, to) in spans_around(dots.top, dots.bottom, &covered) {
                let (from, to) = (Dot { x, y: from }, Dot { x, y: to });
                drawing.primitives.push(Primitive::Line { from, to, role });
            }
        }
    }

    /// The grid's rules from a line, its pitch rows on their lines: the frame, the line under the step numbers, the
    /// step lines, and the boundary under each row that starts an octave but the last.
    fn add_rules(&self, drawing: &mut Drawing, top: u32, rows: &[(u32, &RollRow)]) {
        let Some(dots) = self.rule_dots(top) else { return };
        drawing.primitives.push(dots.frame());
        drawing.primitives.push(dots.across(dots.heading, Role::GridFrame));
        self.add_step_lines(drawing, &dots, rows);
        let above_last = &rows[..rows.len().saturating_sub(1)];
        for (line, _) in above_last.iter().filter(|(_, row)| row.starts_an_octave) {
            drawing.primitives.push(dots.across((line + 1) * DOTS_DOWN, Role::OctaveBoundary));
        }
    }

    /// The grid's shapes over its text, which a drawing holds from a line: the glow under the step sounding, the
    /// rules, the notes as boxes, the cursor's outline, and where the line of the moment playing can stand.
    pub fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        let rows: Vec<(u32, &RollRow)> = (top as u32..)
            .zip(&self.parts)
            .filter_map(|(line, part)| match part {
                RollPart::Pitch(row) => Some((line, row)),
                _ => None,
            })
            .collect();
        let (Some((first, _)), Some((last, _))) = (rows.first(), rows.last()) else { return };
        let lines = (*first, *last);
        self.add_glow(drawing, lines);
        self.add_rules(drawing, top as u32, &rows);
        for (line, row) in &rows {
            self.add_notes(drawing, *line, row);
        }
        for (line, row) in &rows {
            self.add_cursor(drawing, *line, row);
        }
        drawing.play_head = self.play_head_span(lines);
        drawing.widen_to_shapes();
    }

    fn cursor_cell(&self, row: &RollRow, top: usize) -> Option<WidgetArea> {
        let (step, _, _) = row.steps.iter().find(|(_, _, cell)| cell.selected)?;
        Some(WidgetArea {
            left: self.cell_column(*step)?,
            top,
            size: Size { width: CELL_WIDTH, height: 1 },
        })
    }

    fn add_lights(&self, line: &Text) -> Text {
        let columns: Vec<usize> =
            self.keyswitched.iter().filter_map(|step| self.mark_column(*step)).collect();
        with_keyswitch_lights(line, &columns)
    }
}

impl RollGrid {
    pub fn draw(&self, map: &mut Map) -> Vec<Text> {
        let mut lines = Vec::new();
        let mut lights_drawn = self.keyswitched.is_empty();
        for part in &self.parts {
            let mut line = self.part_line(part);
            if let RollPart::Pitch(row) = part {
                if let Some(area) = self.cursor_cell(row, lines.len()) {
                    map.mark_cursor(area);
                }
                if !lights_drawn {
                    line = self.add_lights(&line);
                    lights_drawn = true;
                }
            }
            lines.push(line);
        }
        lines
    }
}

#[cfg(test)]
mod tests {

    use llamatron_strings::marks;

    use super::*;
    use crate::pattern_grid::{CellEdge, LabelKind, RollCell, RuledLineKind};

    const FIRST: usize = 0;
    const LAST: usize = 4;
    const CURSOR_STEP: usize = 1;
    const LABEL_WIDTH: usize = 8;
    /// A quarter of a cell's dots, by its count of quarters.
    const QUARTERS: u32 = 4;
    /// The line of the drawing the grid's one pitch row stands on: under the top rule, the step numbers and the
    /// heading.
    const PITCH_LINE: usize = 3;
    /// The degrees of an octave of the tests' rows, the lowest of each a multiple of it.
    const PER_OCTAVE: i64 = 7;
    /// Unicode's block of box drawing characters.
    const BOX_DRAWING: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257F}';

    /// A pitch row of the grid's four steps, its cells as given, the line before each cell inside a note covered.
    fn row_of(pitch: i64, cells: Vec<RollCell>) -> RollRow {
        let edge = |cell: &RollCell, step: usize| match cell.start {
            Some(start) if start < step => CellEdge::Covered,
            _ => CellEdge::Divider,
        };
        let steps = (FIRST..LAST).zip(cells).map(|(step, cell)| (step, edge(&cell, step), cell));
        RollRow {
            pitch,
            label: "C4".to_string(),
            label_kind: LabelKind::Plain,
            steps: steps.collect(),
            beats: BeatSteps::default(),
            starts_an_octave: pitch.rem_euclid(PER_OCTAVE) == 0,
        }
    }

    /// A grid of four steps and pitch rows, the cursor's step on the row that has it.
    fn roll_of_rows(rows: Vec<RollRow>) -> RollGrid {
        let mut parts = vec![
            RollPart::Rule(RuledLineKind::Top),
            RollPart::StepNumbers,
            RollPart::Rule(RuledLineKind::Heading),
        ];
        parts.extend(rows.into_iter().map(RollPart::Pitch));
        parts.push(RollPart::Rule(RuledLineKind::Bottom));
        RollGrid {
            parts,
            first: FIRST,
            last: LAST,
            beats: BeatSteps::default(),
            sounding: None,
            keyswitched: vec![FIRST],
            label_width: LABEL_WIDTH,
        }
    }

    /// A grid of four steps and one pitch row, its cells as given, the cursor's step on the row.
    fn roll_of(cells: Vec<RollCell>) -> RollGrid {
        roll_of_rows(vec![row_of(0, cells)])
    }

    /// The lines of a role, each from its first dot to its last.
    fn lines_of(drawing: &Drawing, wanted: Role) -> Vec<(Dot, Dot)> {
        let lines = drawing.primitives.iter().filter_map(|primitive| match primitive {
            Primitive::Line { from, to, role } if *role == wanted => Some((*from, *to)),
            _ => None,
        });
        lines.collect()
    }

    /// The lines at the left of a step, whatever their role.
    fn step_lines_at(grid: &RollGrid, drawing: &Drawing, step: usize) -> Vec<(Dot, Dot)> {
        let x = column_middle(grid.cell_column(step).expect("the step on screen") - EDGE_WIDTH);
        let roles = [Role::StepLine, Role::BeatLine, Role::BarLine];
        let all = roles.iter().flat_map(|role| lines_of(drawing, *role));
        all.filter(|(from, to)| from.x == x && to.x == x).collect()
    }

    #[test]
    fn the_rolls_text_draws_no_box_character_its_rules_being_lines() {
        let grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        let drawing = shapes_of(&grid);
        let is_box = |character: char| BOX_DRAWING.contains(&character);
        let boxed: Vec<&String> =
            drawing.lines.iter().filter(|line| line.chars().any(is_box)).collect();
        assert_eq!(boxed, Vec::<&String>::new(), "no line of text draws a rule");
        let frame = boxes_of(&drawing, Role::GridFrame);
        let (top, bottom) = (line_middle(0), line_middle(grid.parts.len() as u32 - 1));
        assert_eq!(frame.len(), 1, "one frame round the grid");
        assert_eq!((frame[0].top, frame[0].top + frame[0].height), (top, bottom));
        let heading = lines_of(&drawing, Role::GridFrame);
        assert_eq!(heading.len(), 1, "one line under the step numbers");
    }

    #[test]
    fn a_note_breaks_the_step_line_it_covers_and_leaves_the_others_whole() {
        let grid = roll_of(cells_with_note(CellKind::Note, CELL_DOTS));
        let drawing = shapes_of(&grid);
        let (top, bottom) = (line_middle(0), line_middle(grid.parts.len() as u32 - 1));
        let whole = vec![(top, bottom)];
        let spans = |step: usize| -> Vec<(u32, u32)> {
            step_lines_at(&grid, &drawing, step).iter().map(|(from, to)| (from.y, to.y)).collect()
        };
        assert_eq!(spans(CURSOR_STEP), whole, "the line before the note runs whole");
        let row_top = PITCH_LINE as u32 * DOTS_DOWN;
        let broken = vec![(top, row_top), (row_top + DOTS_DOWN, bottom)];
        assert_eq!(spans(CURSOR_STEP + 1), broken, "the line inside the note stops at its row");
    }

    #[test]
    fn an_octaves_boundary_stands_under_its_lowest_row_and_never_under_the_last_row() {
        let rows =
            |pitches: &[i64]| pitches.iter().map(|pitch| row_of(*pitch, empty_cells())).collect();
        let octave_start = 0;
        let drawing =
            shapes_of(&roll_of_rows(rows(&[octave_start + 1, octave_start, octave_start - 1])));
        let start_row = 1;
        let under_start = (PITCH_LINE + start_row + 1) as u32 * DOTS_DOWN;
        let boundaries = lines_of(&drawing, Role::OctaveBoundary);
        let heights: Vec<(u32, u32)> = boundaries.iter().map(|(from, to)| (from.y, to.y)).collect();
        assert_eq!(
            heights,
            vec![(under_start, under_start)],
            "one boundary, under the octave's start"
        );
        let drawing = shapes_of(&roll_of_rows(rows(&[octave_start + 1, octave_start])));
        assert_eq!(lines_of(&drawing, Role::OctaveBoundary), Vec::new(), "none under the last row");
    }

    /// Empty cells, the cursor on its step.
    fn empty_cells() -> Vec<RollCell> {
        (FIRST..LAST).map(|step| RollCell::of(CellKind::Empty, step == CURSOR_STEP)).collect()
    }

    /// A note of a kind starting on the cursor's step and lasting into the next a part of its cell's dots, the cursor
    /// on its start.
    fn cells_with_note(kind: CellKind, last_dots: u32) -> Vec<RollCell> {
        let mut cells = empty_cells();
        let note = RollCell {
            kind,
            mark: None,
            start: Some(CURSOR_STEP),
            dots: CELL_DOTS,
            selected: true,
        };
        cells[CURSOR_STEP] = note.clone();
        cells[CURSOR_STEP + 1] = RollCell { dots: last_dots, selected: false, ..note };
        cells
    }

    fn shapes_of(grid: &RollGrid) -> Drawing {
        let mut drawing = Drawing::from_lines(&grid.draw(&mut Map::default()));
        grid.add_shapes(&mut drawing, 0);
        drawing
    }

    /// The boxes of a role, as areas.
    fn boxes_of(drawing: &Drawing, wanted: Role) -> Vec<DotArea> {
        let boxes = drawing.primitives.iter().filter_map(|primitive| match primitive {
            Primitive::Box { area, role } if *role == wanted => Some(*area),
            _ => None,
        });
        boxes.collect()
    }

    fn dot_of(grid: &RollGrid, step: usize) -> u32 {
        grid.cell_dot(step).expect("the step on screen")
    }

    /// A note lasting a step and a quarter is one box, from its first cell's left to a quarter of the way into its
    /// second, across the line between them, standing in its row.
    #[test]
    fn a_note_is_one_box_as_long_as_it_sounds() {
        let quarter = CELL_DOTS / QUARTERS;
        let grid = roll_of(cells_with_note(CellKind::Note, quarter));
        let notes = boxes_of(&shapes_of(&grid), Role::Note);
        assert_eq!(notes.len(), 1, "{notes:?}");
        let note = notes[0];
        assert_eq!(note.left, dot_of(&grid, CURSOR_STEP));
        assert_eq!(note.left + note.width, dot_of(&grid, CURSOR_STEP + 1) + quarter);
        let row_top = PITCH_LINE as u32 * DOTS_DOWN;
        assert!(note.top > row_top && note.top + note.height < row_top + DOTS_DOWN);
    }

    #[test]
    fn a_chords_other_note_and_a_note_whose_root_is_moved_each_draw_in_their_role() {
        for (kind, role) in
            [(CellKind::Ghost, Role::ChordNote), (CellKind::Hollow, Role::HollowNote)]
        {
            let drawing = shapes_of(&roll_of(cells_with_note(kind, CELL_DOTS)));
            assert_eq!(boxes_of(&drawing, role).len(), 1, "{kind:?}");
            assert!(boxes_of(&drawing, Role::Note).is_empty(), "{kind:?}");
        }
    }

    /// A grab's or an accidental's mark on a note stands on the note's box in the role of text on a note.
    #[test]
    fn a_mark_on_a_note_is_text_on_the_note() {
        let mut cells = cells_with_note(CellKind::Note, CELL_DOTS);
        cells[CURSOR_STEP].mark = Some(marks::MSG_GRAB_NOTE_MARK.to_string());
        let grid = roll_of(cells);
        let drawing = shapes_of(&grid);
        let column = grid.mark_column(CURSOR_STEP).expect("the step on screen") as u32;
        let on_note: Vec<&RoleRun> = drawing.runs_of(Role::OnNote).collect();
        assert_eq!(on_note.len(), 1);
        assert_eq!((on_note[0].line, on_note[0].column), (PITCH_LINE as u32, column));
    }

    /// The cursor's outline on a note stands around the whole note, as long as it sounds, the grip on the note's
    /// right edge; and nothing of the cell is drawn inverted.
    #[test]
    fn the_cursor_outlines_the_note_it_is_on_with_its_grip_at_the_notes_end() {
        let half = CELL_DOTS / 2;
        let grid = roll_of(cells_with_note(CellKind::Note, half));
        let drawing = shapes_of(&grid);
        let cursor = boxes_of(&drawing, Role::Cursor);
        assert_eq!(cursor.len(), 1);
        let end = dot_of(&grid, CURSOR_STEP + 1) + half;
        assert!(cursor[0].left < dot_of(&grid, CURSOR_STEP));
        assert!(cursor[0].left + cursor[0].width > end);
        let grip = boxes_of(&drawing, Role::CursorGrip);
        assert_eq!(grip.len(), 1);
        let outline_right = cursor[0].left + cursor[0].width;
        assert_eq!(grip[0].left, end);
        assert!(
            grip[0].left + grip[0].width > outline_right,
            "the grip stands out past the outline"
        );
        assert!(grip[0].height < cursor[0].height, "the grip is shorter than the outline");
        assert_eq!(drawing.runs_of(Role::Cursor).count(), 0);
    }

    #[test]
    fn the_cursor_outlines_an_empty_cell_without_a_grip() {
        let grid = roll_of(empty_cells());
        let drawing = shapes_of(&grid);
        let cursor = boxes_of(&drawing, Role::Cursor);
        assert_eq!(cursor.len(), 1);
        let left = dot_of(&grid, CURSOR_STEP);
        assert!(cursor[0].left < left && cursor[0].left + cursor[0].width > left + CELL_DOTS);
        assert_eq!(cursor[0].top, PITCH_LINE as u32 * DOTS_DOWN);
        assert!(boxes_of(&drawing, Role::CursorGrip).is_empty());
    }

    /// The step sounding glows under its cell down the pitch rows, and the play head can stand across every step on
    /// screen, down the same rows.
    #[test]
    fn the_step_sounding_glows_and_the_play_head_spans_the_pitch_rows() {
        let mut grid = roll_of(empty_cells());
        let sounding = 2;
        grid.sounding = Some(sounding);
        let drawing = shapes_of(&grid);
        let glow = boxes_of(&drawing, Role::Playing);
        assert_eq!(glow.len(), 1);
        let left = dot_of(&grid, sounding);
        assert!(glow[0].left < left && glow[0].left + glow[0].width > left + CELL_DOTS);
        let span = drawing.play_head.expect("where the play head can stand");
        assert_eq!((span.first_step, span.last_step), (FIRST as u32, LAST as u32));
        assert_eq!((span.top, span.bottom), (glow[0].top, glow[0].top + glow[0].height));
        let start = span.dot(sounding as u32, 0.0).expect("the step on screen");
        assert!(start < left && start + span.step_width == left + CELL_DOTS);
        assert_eq!(span.dot(LAST as u32, 0.0), None, "a step off screen");
    }

    #[test]
    fn nothing_glows_while_nothing_sounds() {
        let drawing = shapes_of(&roll_of(empty_cells()));
        assert!(boxes_of(&drawing, Role::Playing).is_empty());
    }

    #[test]
    fn the_roll_lights_keyswitches_and_reports_the_cursors_cell() {
        let grid = roll_of(empty_cells());
        let mut map = Map::default();
        let lines = grid.draw(&mut map);
        let light = marks::MSG_KEYSWITCH_LIGHT.chars().next();
        let lit_column = grid.mark_column(grid.first);
        let lit = lit_column.and_then(|column| lines[PITCH_LINE].text().chars().nth(column));
        assert_eq!(lit, light);
        let cell = map.cursor().expect("the cursor's cell is reported");
        assert_eq!(cell.top, PITCH_LINE);
        assert_eq!(Some(cell.left), grid.cell_column(CURSOR_STEP));
    }
}
