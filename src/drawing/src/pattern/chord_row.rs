// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row over a piano roll's steps: its label, each bar's number over its first step's, and the name and the notes of
//! the chord that sounds under the pattern, where the bar starts or the chord's name is.

use std::collections::BTreeSet;

use llamatron_model::objects::pattern::chord_spans::SoundingChord;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_strings::labels;

use crate::pattern_grid::{heading_label, StepColumns, StepSpan};
use crate::text::{cell_width, Text};
use crate::{Styles, ELLIPSIS, LABEL_GAP, SPACE};

/// A chord as the row shows it: its name, its root's name, and its notes' names.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ChordShown {
    name: String,
    root: String,
    notes: String,
}

/// A place on screen where a bar starts or a chord's name is: its step, the bar's number where a bar starts, and the chord
/// named there.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ChordRowPlace {
    step: usize,
    bar: Option<String>,
    chord: Option<ChordShown>,
}

/// The places on screen, from the left; the bar and the chord at the left edge begin there wherever they started.
pub struct ChordRow {
    places: Vec<ChordRowPlace>,
}

/// The columns left blank between the line a place starts at and its first word.
const PLACE_GAP: usize = 1;

/// The columns a chord's name takes past its characters, as it is drawn larger than the text around it.
const NAME_MARGIN: usize = 1;

/// A word of a place: its first column, its text, in the middle of as many columns as it takes, and its style.
struct ChordRowWord {
    column: usize,
    text: String,
    width: usize,
    style: &'static str,
}

/// A step of a pattern where a bar starts or a chord's name is: the bar's place among the pattern's where one starts, and
/// the chord named there.
pub(super) struct ChordPlace<'a> {
    pub(super) step: usize,
    pub(super) bar: Option<usize>,
    pub(super) chord: Option<&'a SoundingChord>,
}

/// The steps, among some, that a bar or a chord starts on, and the first of them.
fn starting_steps(chords: &[SoundingChord], span: StepSpan<'_>) -> BTreeSet<usize> {
    let bars = span.beats.bar_starts().map(|start| start.ceil() as usize);
    let chords = chords.iter().map(|chord| chord.steps().start);
    let steps = bars.chain(chords).chain([span.first]);
    steps.filter(|step| (span.first..span.last).contains(step)).collect()
}

/// The places among some steps where a bar starts or one of some chords has its name, the first of the steps always one. A
/// chord struck again in its bar with no other chord between is named once, so that its name has room.
pub(super) fn chord_places<'a>(
    chords: &'a [SoundingChord],
    span: StepSpan<'_>,
) -> Vec<ChordPlace<'a>> {
    let mut places: Vec<ChordPlace<'a>> = Vec::new();
    let mut before = None;
    for step in starting_steps(chords, span) {
        let now = span.beats.bar(step);
        let bar = (before != Some(now)).then_some(now);
        let chord = chords.iter().find(|chord| chord.steps().contains(&step));
        let named = places.last().and_then(|place| place.chord);
        let is_named = named.zip(chord).is_some_and(|(named, chord)| named.is_named_as(chord));
        if bar.is_some() || !is_named {
            places.push(ChordPlace { step, bar, chord });
        }
        before = Some(now);
    }
    places
}

impl ChordRow {
    /// The row over a roll's steps on screen.
    pub fn new(roll: &Roll<'_>, span: StepSpan<'_>) -> ChordRow {
        let place = |ChordPlace { step, bar, chord }: ChordPlace<'_>| ChordRowPlace {
            step,
            bar: bar.map(|bar| (bar + 1).to_string()),
            chord: chord.map(|chord| shown(roll, chord)),
        };
        ChordRow { places: chord_places(roll.chords(), span).into_iter().map(place).collect() }
    }

    /// The words of the row's places, from the left: at each the bar's number, the chord's name and its notes, as many of
    /// them as fit before the next place.
    fn words(&self, columns: &StepColumns<'_>) -> Vec<ChordRowWord> {
        let next = self.places.iter().skip(1).map(|place| Some(place.step)).chain([None]);
        let mut words = Vec::new();
        for (place, next) in self.places.iter().zip(next) {
            let Some(cell) = columns.cell_column(place.step) else { continue };
            let end = next.and_then(|step| columns.cell_column(step)).map(|column| column - 1);
            let end = end.unwrap_or(columns.right_column());
            words.extend(place.words(cell, end, columns.widths.cell));
        }
        words
    }

    /// The row as text, as wide as the grid: its label over the step numbers' label, the names in their own style, the
    /// bars' numbers and the notes in the one of the other text over the steps.
    pub fn line(&self, columns: &StepColumns<'_>) -> Text {
        let mut line = heading_label(labels::MSG_BAR_HEADING, columns.widths);
        for word in self.words(columns) {
            line.append(&SPACE.repeat(word.column - line.cell_len()), Styles::PLAIN);
            line.append_cell(word.text.trim(), word.width, word.style);
        }
        let width = columns.right_column() + 1;
        line.append(&SPACE.repeat(width.saturating_sub(line.cell_len())), Styles::PLAIN);
        line
    }
}

/// A chord as the scale of a roll's rows spells it.
fn shown(roll: &Roll<'_>, chord: &SoundingChord) -> ChordShown {
    let (name, root) = (roll.chord_name(chord), roll.chord_root_name(chord));
    ChordShown { name, root, notes: roll.chord_note_names(chord) }
}

impl ChordShown {
    /// The columns the name takes.
    fn name_width(&self) -> usize {
        cell_width(&self.name) + NAME_MARGIN
    }

    /// The column the name starts at after a bar's number whose cell ends before a column: a gap from the cell where the
    /// name then fits before another column, else right after the cell.
    fn start_after_number(&self, cell_end: usize, end: usize) -> usize {
        let after_gap = cell_end + LABEL_GAP;
        if after_gap + self.name_width() <= end {
            after_gap
        } else {
            cell_end
        }
    }

    /// The name where it fits a number of columns, else its root alone with the mark of a text cut short, so that no part
    /// of the name reads as another chord's, else that mark alone.
    fn fitting_name(&self, room: usize) -> String {
        if self.name_width() <= room {
            return self.name.clone();
        }
        let cut = format!("{}{ELLIPSIS}", self.root);
        if cell_width(&cut) <= room {
            cut
        } else {
            ELLIPSIS.to_string()
        }
    }

    /// The name from a column to before another, cut short where it does not fit, and the notes after it where they fit;
    /// nothing where the columns are the same.
    fn words(&self, start: usize, end: usize) -> Vec<ChordRowWord> {
        let room = end.saturating_sub(start);
        if room == 0 {
            return Vec::new();
        }
        let text = self.fitting_name(room);
        let width = (cell_width(&text) + NAME_MARGIN).min(room);
        let name = ChordRowWord { column: start, text, width, style: Styles::CHORD_NAME };
        let after_name = start + width + LABEL_GAP;
        let notes = ChordRowWord {
            column: after_name,
            text: self.notes.clone(),
            width: cell_width(&self.notes),
            style: Styles::OVER_STEPS,
        };
        let has_room = notes.column + notes.width <= end;
        std::iter::once(name).chain(has_room.then_some(notes)).collect()
    }
}

impl ChordRowPlace {
    /// The words shown from the cell of the place's step to before a column: the bar's number in the middle of the cell, as
    /// the step's number under it is, and the chord after it.
    fn words(&self, cell: usize, end: usize, cell_width: usize) -> Vec<ChordRowWord> {
        let number = self.bar.iter().map(|bar| ChordRowWord {
            column: cell,
            text: bar.clone(),
            width: cell_width,
            style: Styles::OVER_STEPS,
        });
        let Some(chord) = &self.chord else { return number.collect() };
        let start = match self.bar {
            Some(_) => chord.start_after_number(cell + cell_width, end),
            None => cell + PLACE_GAP,
        };
        number.chain(chord.words(start, end)).collect()
    }
}
