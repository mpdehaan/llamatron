// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's piano roll shows, read from its drawing as a person reads it: its rows and its steps by their labels,
//! the rows shaded at a step, the text over the steps, the notes, and the whole pattern drawn small over them.

use std::collections::BTreeSet;
use std::ops::Range;

use llamatron_drawing::drawn::{DotArea, Drawing, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use llamatron_drawing::pattern_grid::{line_middle, CELL_WIDTH, EDGE_WIDTH};
use llamatron_drawing::SPACE;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::NOTE_LETTERS;
use llamatron_strings::labels::MSG_STEP_HEADING;

use super::box_areas;
use crate::window::input::UiGridCell;

/// A note drawn in the roll: its row's note, such as "Eb5", its first step and its last, counted from 1.
pub type UiRollNote = (String, usize, usize);

/// A step's width in dots, its line included, and how many of the shortest notes read are as long as one: a note over less
/// of a step is not read as on it.
const STEP_DOTS: u32 = (CELL_WIDTH + EDGE_WIDTH) as u32 * DOTS_ACROSS;
const SHORTEST_NOTES: u32 = 4;

/// A piano roll's drawing, read.
pub struct UiRollShown<'a> {
    drawing: &'a Drawing,
    /// The line of the steps' numbers.
    numbers: usize,
}

impl<'a> UiRollShown<'a> {
    /// The roll a drawing is of; none where the drawing has no line of steps' numbers.
    pub fn new(drawing: &'a Drawing) -> Option<UiRollShown<'a>> {
        let is_numbers = |line: &String| line.trim_start().starts_with(MSG_STEP_HEADING.trim());
        let numbers = drawing.lines.iter().position(is_numbers)?;
        Some(UiRollShown { drawing, numbers })
    }

    /// The rows on screen from the top, each by its note, such as "Eb5", and its line.
    pub fn rows(&self) -> Vec<(String, u32)> {
        let lines = (0..).zip(&self.drawing.lines).skip(self.numbers + 1);
        let labels = lines.filter_map(|(line, text)| Some((text.split_whitespace().next()?, line)));
        let is_note = |(label, _): &(&str, u32)| label.starts_with(|c| NOTE_LETTERS.contains(c));
        labels.filter(is_note).map(|(label, line)| (label.to_string(), line)).collect()
    }

    /// The steps on screen, counted from 1, each with the column its number starts on.
    pub fn steps(&self) -> Vec<(usize, usize)> {
        let line: Vec<char> = self.drawing.lines[self.numbers].chars().collect();
        let is_start =
            |at: &usize| line[*at].is_ascii_digit() && !line[at.saturating_sub(1)].is_ascii_digit();
        let starts = (1..line.len()).filter(is_start);
        let number = |at: usize| {
            let digits = line[at..].iter().take_while(|c| c.is_ascii_digit());
            Rational::parse_whole(&digits.collect::<String>()).ok()
        };
        starts.filter_map(|at| Some((number(at)?, at))).collect()
    }

    /// The dot across in the middle of a step's cell; none for a step off screen.
    fn step_middle(&self, step: usize) -> Option<u32> {
        let (_, column) = self.steps().into_iter().find(|(number, _)| *number == step)?;
        let digits = step.to_string().len();
        Some((column * 2 + digits) as u32 * DOTS_ACROSS / 2)
    }

    /// The character in the middle of a step's cell on the row of a note; none where either is off screen.
    pub fn cell(&self, note: &str, step: usize) -> Option<UiGridCell> {
        let (_, line) = self.rows().into_iter().find(|(label, _)| label == note)?;
        Some(UiGridCell::new(line, self.step_middle(step)? / DOTS_ACROSS))
    }

    /// The notes whose rows are shaded at a step as a chord's are.
    pub fn shaded(&self, step: usize) -> BTreeSet<String> {
        let shaded = box_areas(self.drawing, Role::ChordCell);
        let Some(x) = self.step_middle(step) else { return BTreeSet::new() };
        let is_shaded = |(_, line): &(String, u32)| {
            shaded.iter().any(|area| contains(area, (x, line_middle(*line))))
        };
        self.rows().into_iter().filter(is_shaded).map(|(note, _)| note).collect()
    }

    /// Whether any row on screen is shaded as a chord's note.
    pub fn is_shaded(&self) -> bool {
        !box_areas(self.drawing, Role::ChordCell).is_empty()
    }

    /// The rows under which an octave's line is drawn from the grid's left side to its right, over every shade.
    pub fn octave_ends(&self) -> Vec<String> {
        let shapes = &self.drawing.primitives;
        let is_shade = |shape: &Primitive| {
            matches!(shape.role(), Role::ChordCell | Role::OutsideRow | Role::CursorLabel)
        };
        let over_shades = shapes.iter().rposition(is_shade).map_or(0, |last| last + 1);
        let lines = self.lines_across(&shapes[over_shades..], Role::OctaveBoundary);
        let has_line = |(_, line): &(String, u32)| lines.contains(&((line + 1) * DOTS_DOWN));
        self.rows().into_iter().filter(has_line).map(|(note, _)| note).collect()
    }

    /// Whether the grid's frame has its line under the last row on screen.
    pub fn is_framed_under_rows(&self) -> bool {
        let last = self.rows().last().map_or(u32::MAX, |(_, line)| (line + 1) * DOTS_DOWN);
        let lines = self.lines_across(&self.drawing.primitives, Role::GridFrame);
        lines.into_iter().any(|down| down >= last)
    }

    /// The dots down of the lines of a role that cross the whole grid, its rows' names included, among some shapes.
    fn lines_across(&self, shapes: &[Primitive], role: Role) -> Vec<u32> {
        let across = |shape: &Primitive, role: Role| match shape {
            Primitive::Line { from, to, role: drawn } if *drawn == role && from.y == to.y => {
                Some((from.x, to.x, from.y))
            }
            _ => None,
        };
        let all = &self.drawing.primitives;
        let sides = all.iter().find_map(|shape| across(shape, Role::GridFrame));
        let is_whole = |(left, right, _): &(u32, u32, u32)| {
            sides.is_some_and(|(from, to, _)| (*left, *right) == (from, to))
        };
        let lines: Vec<_> = shapes.iter().filter_map(|shape| across(shape, role)).collect();
        lines.into_iter().filter(is_whole).map(|(_, _, down)| down).collect()
    }

    /// The words of the row over the steps' numbers from a step to before another, one space between them, such as
    /// "2 Eb Eb G Bb"; to the row's end where the other is off screen.
    pub fn words_over(&self, steps: Range<usize>) -> String {
        let over = &self.drawing.lines[..self.numbers];
        let line = over.iter().rfind(|line| !line.trim().is_empty());
        let characters: Vec<char> = line.map(|line| line.chars().collect()).unwrap_or_default();
        let left = |step| {
            let middle = self.step_middle(step)? / DOTS_ACROSS;
            Some((middle as usize).saturating_sub(CELL_WIDTH / 2))
        };
        let from = left(steps.start).unwrap_or(characters.len()).min(characters.len());
        let to = left(steps.end).unwrap_or(characters.len()).clamp(from, characters.len());
        let words: String = characters[from..to].iter().collect();
        words.split_whitespace().collect::<Vec<_>>().join(SPACE)
    }

    /// The notes drawn in a role, each by its row and the steps it covers.
    pub fn notes(&self, role: Role) -> BTreeSet<UiRollNote> {
        let steps = self.steps();
        let notes = box_areas(self.drawing, role).into_iter().filter_map(|area| {
            let is_on = |(_, line): &(String, u32)| {
                contains(&area, (area.left + area.width / 2, line_middle(*line)))
            };
            let (label, _) = self.rows().into_iter().find(is_on)?;
            let half = STEP_DOTS / 2;
            let mut covered = steps.iter().map(|(step, _)| *step).filter(|step| {
                let middle = self.step_middle(*step).unwrap_or_default();
                let left = area.left.max(middle.saturating_sub(half));
                let right = (area.left + area.width).min(middle + half);
                right.saturating_sub(left) * SHORTEST_NOTES >= STEP_DOTS
            });
            let first = covered.next()?;
            Some((label, first, covered.next_back().unwrap_or(first)))
        });
        notes.collect()
    }

    /// The whole pattern drawn small over the roll; none where the glass has no room for it.
    pub fn overview(&self) -> Option<UiOverviewShown<'a>> {
        let area = self.drawing.primitives.iter().find_map(|shape| match shape {
            Primitive::Notes { area, .. } => Some(*area),
            _ => None,
        })?;
        Some(UiOverviewShown { drawing: self.drawing, area })
    }
}

/// Whether a dot is in an area.
fn contains(area: &DotArea, (x, y): (u32, u32)) -> bool {
    let is_across = (area.left..area.left + area.width).contains(&x);
    is_across && (area.top..area.top + area.height).contains(&y)
}

/// A whole pattern drawn small over its piano roll, read.
pub struct UiOverviewShown<'a> {
    drawing: &'a Drawing,
    /// Where its notes are drawn, as wide as all of it.
    area: DotArea,
}

impl UiOverviewShown<'_> {
    /// The dots across it is drawn between.
    pub fn across(&self) -> Range<u32> {
        self.area.left..self.area.left + self.area.width
    }

    /// The dots across the frame around the part on screen is drawn between.
    pub fn frame(&self) -> Range<u32> {
        let frame = box_areas(self.drawing, Role::PartOnScreen).into_iter().next();
        frame.map(|area| area.left..area.left + area.width).unwrap_or_default()
    }

    /// Its first line.
    fn line(&self) -> u32 {
        let frame = box_areas(self.drawing, Role::PartOnScreen).into_iter().next();
        frame.map_or(self.area.top, |area| area.top) / DOTS_DOWN
    }

    /// The words on its first line: how many bars the pattern has, then its chords' names.
    pub fn words(&self) -> Vec<String> {
        let line = self.drawing.lines.get(self.line() as usize);
        let words = line.into_iter().flat_map(|line| line.split_whitespace());
        words.map(str::to_string).collect()
    }

    /// How many bar lines cross it.
    pub fn bar_lines(&self) -> usize {
        let is_across = |shape: &&Primitive| match shape {
            Primitive::Line { from, to, role: Role::StepLine } => {
                from.x == to.x && from.y / DOTS_DOWN == self.line()
            }
            _ => false,
        };
        self.drawing.primitives.iter().filter(is_across).count()
    }

    /// The character of its first line a share of the way across it, from 0 at its left to 1 at its right.
    pub fn cell_at(&self, share: f64) -> UiGridCell {
        let x = f64::from(self.area.left) + share * f64::from(self.area.width);
        UiGridCell::new(self.line(), x as u32 / DOTS_ACROSS)
    }
}
