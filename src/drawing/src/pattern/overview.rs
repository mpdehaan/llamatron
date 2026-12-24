// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The whole of a pattern drawn small over its piano roll: its notes, its bar lines and the names of the chords under it,
//! with a frame around the part on screen.

use std::ops::Range;

use llamatron_math::Rational;
use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_strings::{fill, marks, named};

use crate::clip_picture::{whole_pattern_boxes, PictureBox};
use crate::drawn::{Dot, DotArea, Drawing, PlayHeadSpan, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use crate::pattern::chord_row::{chord_places, ChordPlace};
use crate::pattern_grid::{column_middle, PatternGridWidths, StepSpan, EDGE_WIDTH};
use crate::text::{cell_width, Text};
use crate::{fit, Styles, SPACE};

/// The lines the overview takes.
pub const OVERVIEW_LINES: usize = 2;
/// The dots between its notes and the line of its frame over them or under them.
const FRAME_MARGIN: u32 = 1;
/// The columns between the chords' names.
const NAME_GAP: usize = 1;

/// The whole pattern small: its count of steps and those on screen, where its bars start, its notes, its chords' names
/// by the steps they and its bars start on, and the columns it is drawn between.
pub struct Overview {
    steps: usize,
    on_screen: Range<usize>,
    bar_starts: Vec<Rational>,
    notes: Vec<PictureBox>,
    chords: Vec<(usize, String)>,
    label_width: usize,
    right_column: usize,
}

impl Overview {
    /// The overview of a roll's pattern, its left edge over the first step's, its right edge at a column.
    pub fn new(
        roll: &Roll<'_>,
        beats: &BeatSteps,
        on_screen: Range<usize>,
        (label_width, right_column): (usize, usize),
    ) -> Overview {
        let steps = (roll.pattern.step_count() as usize).max(1);
        let bar_starts: Vec<Rational> = beats.bar_starts().collect();
        let whole = Rational::whole(steps as i128);
        let steps_a_bar = bar_starts.get(1).copied().unwrap_or(whole);
        let named = |place: &ChordPlace<'_>| Some((place.step, roll.chord_name(place.chord?)));
        let places = chord_places(roll, StepSpan { first: 0, last: steps, beats });
        Overview {
            steps,
            on_screen,
            notes: whole_pattern_boxes(roll, steps_a_bar),
            chords: places.iter().filter_map(named).collect(),
            bar_starts,
            label_width,
            right_column,
        }
    }

    /// The dots across its left edge and its width.
    fn across(&self) -> (u32, u32) {
        let widths = PatternGridWidths::with_label(self.label_width);
        let left = widths.cell_column(0, 0).map_or(0, |column| column_middle(column - EDGE_WIDTH));
        (left, column_middle(self.right_column) - left)
    }

    /// The dot across a moment of the pattern is at, in steps.
    fn dot(&self, steps: Rational) -> u32 {
        let (left, width) = self.across();
        let share = steps * Rational::whole(width.into()) / Rational::whole(self.steps as i128);
        left + share.round() as u32
    }

    fn step_dot(&self, step: usize) -> u32 {
        self.dot(Rational::whole(step as i128))
    }

    /// The step under a dot across, the first or the last where the dot is past either end.
    pub fn step_toward(&self, x: u32) -> usize {
        let (left, width) = self.across();
        let within = x.saturating_sub(left) as usize * self.steps / (width.max(1) as usize);
        within.min(self.steps - 1)
    }

    /// The step under a dot across; none beside the overview.
    pub fn step_at(&self, x: u32) -> Option<usize> {
        let (left, width) = self.across();
        (left..=left + width).contains(&x).then(|| self.step_toward(x))
    }

    /// Its lines as text: how many bars the pattern has over the rows' labels, and each chord's name where the
    /// chord or a bar of it starts, as far as it fits before the next.
    pub fn lines(&self) -> Vec<Text> {
        let count = self.bar_starts.len();
        let said = if count == 1 { marks::MSG_BAR_SHOWN } else { marks::MSG_BARS_SHOWN };
        let bars = named(said, &[(fill::BARS, count.into())]);
        let mut line = Text::plain(SPACE);
        line.append(&fit(&format!("{SPACE}{bars}"), self.label_width), Styles::PLAIN);
        for (step, name) in &self.chords {
            let column = (self.step_dot(*step) / DOTS_ACROSS) as usize + 1;
            let has_room = column + cell_width(name) <= self.right_column;
            let Some(gap) = column.checked_sub(line.cell_len()).filter(|_| has_room) else {
                continue;
            };
            line.append(&SPACE.repeat(gap), Styles::PLAIN);
            line.append(name, Styles::OVER_STEPS);
            line.append(&SPACE.repeat(NAME_GAP), Styles::PLAIN);
        }
        let mut lines = vec![line];
        lines.resize(OVERVIEW_LINES, Text::default());
        lines
    }

    /// Its shapes over its lines, from a line of the drawing: its frame and its bar lines, the notes, under the chords'
    /// names where it has them, the frame around the part on screen, and where the line of the moment playing can be.
    pub fn add_shapes(&self, drawing: &mut Drawing, top: usize) {
        let (left, width) = self.across();
        let first = top as u32 * DOTS_DOWN;
        let foot = first + OVERVIEW_LINES as u32 * DOTS_DOWN;
        let notes_top = first + if self.chords.is_empty() { FRAME_MARGIN } else { DOTS_DOWN };
        let notes_foot = foot - FRAME_MARGIN;
        let bars = self.bar_starts.iter().map(|start| {
            let x = self.dot(*start);
            let (from, to) = (Dot { x, y: first }, Dot { x, y: foot });
            Primitive::Line { from, to, role: Role::StepLine }
        });
        drawing.primitives.extend(bars);
        let frame = DotArea { left, top: first, width, height: foot - first };
        drawing.primitives.push(Primitive::Box { area: frame, role: Role::GridFrame });
        let area = DotArea { left, top: notes_top, width, height: notes_foot - notes_top };
        let notes = Primitive::Notes { area, boxes: self.notes.clone(), role: Role::Note };
        drawing.primitives.push(notes);
        let shown = self.step_dot(self.on_screen.start);
        let end = self.step_dot(self.on_screen.end);
        let area = DotArea { left: shown, top: first, width: end - shown, height: foot - first };
        drawing.primitives.push(Primitive::Box { area, role: Role::PartOnScreen });
        drawing.overview_play_head = Some(PlayHeadSpan {
            first_step: 0,
            last_step: self.steps as u32,
            left,
            width,
            top: first,
            bottom: foot,
        });
    }
}
