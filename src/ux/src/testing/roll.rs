// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's grid shows, read from its drawing as a person reads it: its rows and its steps by their labels, the
//! rows of the box under it, the rows shaded at a step, the text over the steps, the notes, the cursor, and the whole
//! pattern drawn small over them.

use std::collections::BTreeSet;
use std::ops::Range;

use llamatron_drawing::drawn::{DotArea, Drawing, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use llamatron_drawing::pattern_grid::{line_middle, CELL_WIDTH, EDGE_WIDTH};
use llamatron_drawing::SPACE;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::NOTE_LETTERS;
use llamatron_strings::labels::MSG_STEP_HEADING;
use llamatron_strings::marks::{MSG_CHOSEN_ROW_MARK, MSG_MORE_ABOVE, MSG_MORE_BELOW};

use super::box_areas;
use crate::window::input::{UiGlassRoom, UiGridCell};

/// A note drawn in a grid: its row's name, such as "Eb5", its first step and its last, counted from 1.
pub type UiShownNote = (String, usize, usize);

/// How many of the shortest notes read are as long as a step: a note over less of a step is not read as on it.
const SHORTEST_NOTES: u32 = 4;
/// Three of a kit's lines of text are as tall as two of the Roll's rows.
const TEXT_LINES: u16 = 3;
const NOTE_ROWS: u16 = 2;

/// A glass with room for so many of the Roll's rows and so many characters across.
pub const fn glass_of(note_rows: u16, columns: u16) -> UiGlassRoom {
    let text_lines = note_rows * TEXT_LINES / NOTE_ROWS;
    UiGlassRoom { note_rows, text_lines, columns, field_columns: columns }
}

/// The drawing of a pattern's grid, read.
pub struct UiPatternGridShown<'a> {
    drawing: &'a Drawing,
    /// The line of the steps' numbers.
    numbers: usize,
}

impl<'a> UiPatternGridShown<'a> {
    /// None where the drawing has no line of steps' numbers.
    pub fn new(drawing: &'a Drawing) -> Option<UiPatternGridShown<'a>> {
        let is_numbers = |line: &String| line.trim_start().starts_with(MSG_STEP_HEADING.trim());
        let numbers = drawing.lines.iter().position(is_numbers)?;
        Some(UiPatternGridShown { drawing, numbers })
    }

    /// The rows on screen from the top, each by its name, such as "Eb5" or a drum's, and its line.
    pub fn rows(&self) -> Vec<(String, u32)> {
        self.named_lines(self.row_lines())
    }

    /// The rows on screen of the box under the grid, each by its name and its line.
    pub fn box_rows(&self) -> Vec<(String, u32)> {
        let has_cells = |line: u32| self.drawing.centered.iter().any(|cell| cell.line == line);
        let mut rows = self.named_lines(self.row_lines().end..self.drawing.lines.len() as u32);
        rows.retain(|(_, line)| has_cells(*line));
        rows
    }

    /// The names of the rows of the grid and of the box.
    pub fn cell_names(&self) -> Vec<String> {
        self.rows().into_iter().chain(self.box_rows()).map(|(name, _)| name).collect()
    }

    /// The lines that the map beside the rows is as tall as.
    fn row_lines(&self) -> Range<u32> {
        let map = self.drawing.rows_map.as_ref();
        map.map_or(0..0, |map| {
            let first = map.top / DOTS_DOWN;
            first..first + map.shown
        })
    }

    fn named_lines(&self, lines: Range<u32>) -> Vec<(String, u32)> {
        let first_step = self.steps().first().and_then(|(step, _)| self.step_middle(*step));
        let grid_left = first_step.map_or(0, |middle| middle.saturating_sub(self.step_dots() / 2));
        let named = lines.filter_map(|line| {
            let text = self.drawing.lines.get(line as usize)?;
            let label: String = text.chars().take((grid_left / DOTS_ACROSS) as usize).collect();
            let label = without_mark(label.trim());
            let name = note_named_on(label).unwrap_or(label);
            (!name.is_empty()).then(|| (name.to_string(), line))
        });
        named.collect()
    }

    /// A step's width in dots, its line included.
    fn step_dots(&self) -> u32 {
        let steps = self.steps();
        match steps.as_slice() {
            [(first, left), (second, right), ..] => {
                number_middle(*second, *right) - number_middle(*first, *left)
            }
            _ => (CELL_WIDTH + EDGE_WIDTH) as u32 * DOTS_ACROSS,
        }
    }

    /// The steps on screen, counted from 1, each with the column its number starts on.
    pub fn steps(&self) -> Vec<(usize, usize)> {
        numbers_on(&self.drawing.lines[self.numbers])
    }

    /// The numbers of the bars over the steps, each with the dot across in its middle.
    pub fn bars(&self) -> Vec<(usize, u32)> {
        let numbers = numbers_on(self.line_over());
        numbers.into_iter().map(|(bar, column)| (bar, number_middle(bar, column))).collect()
    }

    /// The names of the two lines over the rows: the bars' and the steps'.
    pub fn headings(&self) -> (&str, &str) {
        fn name(line: &str) -> &str {
            line.split_whitespace().next().unwrap_or_default()
        }
        (name(self.line_over()), name(&self.drawing.lines[self.numbers]))
    }

    /// The line of bars and chords over the steps' numbers.
    fn line_over(&self) -> &str {
        let over = &self.drawing.lines[..self.numbers];
        over.iter().rfind(|line| !line.trim().is_empty()).map_or("", String::as_str)
    }

    /// The dot across in the middle of a step's cell; none for a step off screen.
    pub fn step_middle(&self, step: usize) -> Option<u32> {
        let (_, column) = self.steps().into_iter().find(|(number, _)| *number == step)?;
        Some(number_middle(step, column))
    }

    /// The step on screen that a dot across is in, such as the play head's.
    pub fn step_at(&self, across: f64) -> Option<usize> {
        let step_width = self.step_dots() / DOTS_ACROSS;
        let is_in = |(step, column): &(usize, usize)| {
            let beside = step_width as usize - EDGE_WIDTH - step.to_string().len();
            // The time of a step starts at the line on the left of its cell.
            let left = (*column - beside / 2 - EDGE_WIDTH) as u32;
            let dots = f64::from(left * DOTS_ACROSS)..f64::from((left + step_width) * DOTS_ACROSS);
            dots.contains(&across)
        };
        self.steps().into_iter().find(is_in).map(|(step, _)| step)
    }

    /// The character in the middle of a step's cell on a row of the grid or of the box under it; none where either is off
    /// screen.
    pub fn cell(&self, row: &str, step: usize) -> Option<UiGridCell> {
        let mut rows = self.rows().into_iter().chain(self.box_rows());
        let (_, line) = rows.find(|(name, _)| name == row)?;
        Some(UiGridCell::new(line, self.step_middle(step)? / DOTS_ACROSS))
    }

    /// What a cell of the box says, such as a velocity; none where the cell is off screen.
    pub fn cell_text(&self, row: &str, step: usize) -> Option<String> {
        let UiGridCell { line, column, .. } = self.cell(row, step)?;
        let width = self.step_dots() / DOTS_ACROSS - EDGE_WIDTH as u32;
        let characters = self.drawing.lines[line as usize].chars();
        let cell = characters.skip((column - width / 2) as usize).take(width as usize);
        Some(cell.collect::<String>().trim().to_string())
    }

    /// The row with the mark beside its name, the drum whose hits a kit's lanes show.
    pub fn marked_row(&self) -> Option<String> {
        let is_marked = |(_, line): &(String, u32)| {
            self.drawing.lines[*line as usize].trim_start().starts_with(MSG_CHOSEN_ROW_MARK)
        };
        self.rows().into_iter().find(is_marked).map(|(row, _)| row)
    }

    /// The rows on screen of notes of the scale, which are named with their degree.
    pub fn scale_rows(&self) -> Vec<String> {
        let has_degree = |(_, line): &(String, u32)| {
            let degree = self.drawing.lines[*line as usize].split_whitespace().nth(1);
            degree.is_some_and(|degree| Rational::parse_whole::<u8>(degree).is_ok())
        };
        self.rows().into_iter().filter(has_degree).map(|(row, _)| row).collect()
    }

    /// The last character of a step's cell, which is the right edge of a note that ends there.
    pub fn right_edge(&self, row: &str, step: usize) -> Option<UiGridCell> {
        let UiGridCell { line, column, .. } = self.cell(row, step)?;
        let cell_width = self.step_dots() / DOTS_ACROSS - EDGE_WIDTH as u32;
        Some(UiGridCell::new(line, column + cell_width / 2))
    }

    /// The row and the step that the cursor's outline is on, the first of the steps where it is around a longer note;
    /// none where the cursor is off screen or not in the drawing.
    pub fn cursor(&self) -> Option<(String, usize)> {
        let outline = box_areas(self.drawing, Role::Cursor).into_iter().next()?;
        let is_on = |(_, line): &(String, u32)| {
            contains(&outline, (outline.left + outline.width / 2, line_middle(*line)))
        };
        let (row, _) = self.rows().into_iter().chain(self.box_rows()).find(is_on)?;
        let is_at = |step: &usize| {
            let middle = self.step_middle(*step).unwrap_or_default();
            (outline.left..outline.left + outline.width).contains(&middle)
        };
        Some((row, self.steps().into_iter().map(|(step, _)| step).find(is_at)?))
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

    /// Whether the grid's frame has a line at the top of the first row on screen and at the foot of the last, so that
    /// both are as tall as the rows between them.
    pub fn is_framed_around_rows(&self) -> bool {
        let rows = self.rows();
        let (Some((_, first)), Some((_, last))) = (rows.first(), rows.last()) else { return false };
        let lines = self.lines_across(&self.drawing.primitives, Role::GridFrame);
        [*first, last + 1].iter().all(|line| lines.contains(&(line * DOTS_DOWN)))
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
        let characters: Vec<char> = self.line_over().chars().collect();
        let left = |step| {
            let middle = self.step_middle(step)? / DOTS_ACROSS;
            Some(middle.saturating_sub((self.step_dots() / DOTS_ACROSS - 1) / 2) as usize)
        };
        let from = left(steps.start).unwrap_or(characters.len()).min(characters.len());
        let to = left(steps.end).unwrap_or(characters.len()).clamp(from, characters.len());
        let words: String = characters[from..to].iter().collect();
        words.split_whitespace().collect::<Vec<_>>().join(SPACE)
    }

    /// The notes drawn in a role, each by its row and the steps it covers.
    pub fn notes(&self, role: Role) -> BTreeSet<UiShownNote> {
        let (steps, step_dots) = (self.steps(), self.step_dots());
        let notes = box_areas(self.drawing, role).into_iter().filter_map(|area| {
            let is_on = |(_, line): &(String, u32)| {
                contains(&area, (area.left + area.width / 2, line_middle(*line)))
            };
            let (label, _) = self.rows().into_iter().find(is_on)?;
            let half = step_dots / 2;
            let mut covered = steps.iter().map(|(step, _)| *step).filter(|step| {
                let middle = self.step_middle(*step).unwrap_or_default();
                let left = area.left.max(middle.saturating_sub(half));
                let right = (area.left + area.width).min(middle + half);
                right.saturating_sub(left) * SHORTEST_NOTES >= step_dots
            });
            // A bar ends a little before its note does, so the shortest covers less of its step than that.
            let starts_in = |step: &usize| {
                self.step_middle(*step).is_some_and(|middle| area.left <= middle + half)
            };
            let first = covered.next().or(steps.iter().map(|(step, _)| *step).find(starts_in))?;
            Some((label, first, covered.next_back().unwrap_or(first)))
        });
        notes.collect()
    }

    /// The whole pattern drawn small over the grid; none where the glass has no room for it.
    pub fn overview(&self) -> Option<UiOverviewShown<'a>> {
        let area = self.drawing.primitives.iter().find_map(|shape| match shape {
            Primitive::Notes { area, .. } => Some(*area),
            _ => None,
        })?;
        Some(UiOverviewShown { drawing: self.drawing, area })
    }
}

/// The marks drawn beside the names of rows: the drum whose hits a kit's lanes show, and more rows above or below.
const ROW_MARKS: [&str; 3] = [MSG_CHOSEN_ROW_MARK, MSG_MORE_ABOVE, MSG_MORE_BELOW];

/// A row's name without the mark beside it.
fn without_mark(label: &str) -> &str {
    ROW_MARKS.iter().find_map(|mark| label.strip_prefix(mark)).unwrap_or(label).trim()
}

/// The note a line of the roll is the row of, such as "Eb5": its first word, where that is a letter's note with its
/// octave; none for a line of anything else.
pub fn note_named_on(line: &str) -> Option<&str> {
    let is_note = |word: &&str| {
        word.starts_with(|c| NOTE_LETTERS.contains(c))
            && word.ends_with(|c: char| c.is_ascii_digit())
    };
    line.split_whitespace().next().filter(is_note)
}

/// The numbers on a line of text that are words of their own, each with the column it starts on.
fn numbers_on(line: &str) -> Vec<(usize, usize)> {
    let characters: Vec<char> = line.chars().collect();
    let is_start = |at: &usize| *at == 0 || characters[at - 1].is_whitespace();
    let number = |at: usize| {
        let word = characters[at..].iter().take_while(|c| !c.is_whitespace());
        Some((Rational::parse_whole(&word.collect::<String>()).ok()?, at))
    };
    (0..characters.len()).filter(is_start).filter_map(number).collect()
}

/// The dot across in the middle of a number that starts on a column.
fn number_middle(number: usize, column: usize) -> u32 {
    let digits = number.to_string().len();
    (column * 2 + digits) as u32 * DOTS_ACROSS / 2
}

/// Whether a dot is in an area.
fn contains(area: &DotArea, (x, y): (u32, u32)) -> bool {
    let is_across = (area.left..area.left + area.width).contains(&x);
    is_across && (area.top..area.top + area.height).contains(&y)
}

/// A whole pattern drawn small over its grid, read.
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
        self.drawing.primitives.iter().filter(|shape| shape.role() == Role::MapLine).count()
    }

    /// The character of its first line a share of the way across it, from 0 at its left to 1 at its right.
    pub fn cell_at(&self, share: f64) -> UiGridCell {
        let x = f64::from(self.area.left) + share * f64::from(self.area.width);
        UiGridCell::new(self.line(), x as u32 / DOTS_ACROSS)
    }
}
