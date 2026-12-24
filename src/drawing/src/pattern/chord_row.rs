// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row over a piano roll's steps: each bar's number, and the name and the notes of the chord that sounds under the
//! pattern, where the bar starts or the chord's name is.

use std::collections::BTreeSet;

use llamatron_model::objects::pattern::chord_spans::SoundingChord;
use llamatron_model::objects::pattern::roll::Roll;

use crate::pattern_grid::{StepColumns, StepSpan};
use crate::text::{cell_width, Text};
use crate::{fit, Styles, LABEL_GAP, SPACE};

/// A chord as the row shows it: its name, and its notes' names where its name is not only those.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ChordShown {
    name: String,
    notes: Option<String>,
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
#[derive(Clone)]
struct ChordRowWord {
    column: usize,
    text: String,
    width: usize,
    style: &'static str,
}

impl ChordRowWord {
    /// A chord's name.
    fn from_name(text: &str) -> ChordRowWord {
        let (text, width) = (text.to_string(), cell_width(text) + NAME_MARGIN);
        ChordRowWord { column: 0, text, width, style: Styles::CHORD_NAME }
    }

    /// A bar's number or a chord's notes.
    fn from_detail(text: &str) -> ChordRowWord {
        let (text, width) = (text.to_string(), cell_width(text));
        ChordRowWord { column: 0, text, width, style: Styles::OVER_STEPS }
    }

    /// The word from a column, cut short where it is wider than a room.
    fn placed_in(&self, column: usize, room: usize) -> ChordRowWord {
        let width = self.width.min(room);
        ChordRowWord { column, text: fit(&self.text, width), width, style: self.style }
    }
}

/// A step of a pattern where a bar starts or a chord's name is: the bar's place among the pattern's where one starts, and
/// the chord named there.
pub(super) struct ChordPlace<'a> {
    pub(super) step: usize,
    pub(super) bar: Option<usize>,
    pub(super) chord: Option<&'a SoundingChord>,
}

/// The steps, among some, that a bar starts on or a chord's name starts or ends on, and the first of them.
fn changing_steps(roll: &Roll<'_>, span: StepSpan<'_>) -> BTreeSet<usize> {
    let bars = span.beats.bar_starts().map(|start| start.ceil() as usize);
    let names = roll.chords().iter().map(SoundingChord::named_steps);
    let ends = names.flat_map(|steps| [steps.start, steps.end]);
    let steps = bars.chain(ends).chain([span.first]);
    steps.filter(|step| (span.first..span.last).contains(step)).collect()
}

/// The places among some steps where a bar starts or a chord's name is, the first of the steps always one.
pub(super) fn chord_places<'a>(roll: &Roll<'a>, span: StepSpan<'_>) -> Vec<ChordPlace<'a>> {
    let mut places: Vec<ChordPlace<'a>> = Vec::new();
    let mut before = None;
    for step in changing_steps(roll, span) {
        let now = span.beats.bar(step);
        let bar = (before != Some(now)).then_some(now);
        let chord = roll.chord_named_at(step);
        if bar.is_some() || places.last().is_some_and(|place| place.chord != chord) {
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
        ChordRow { places: chord_places(roll, span).into_iter().map(place).collect() }
    }

    /// The words of the row, from the left: at each place the bar's number, the chord's name and its notes, as many of
    /// them as fit before the next place.
    fn words(&self, columns: &StepColumns<'_>) -> Vec<ChordRowWord> {
        let next = self.places.iter().skip(1).map(|place| Some(place.step)).chain([None]);
        let mut words = Vec::new();
        for (place, next) in self.places.iter().zip(next) {
            let Some(cell) = columns.cell_column(place.step) else { continue };
            let end = next.and_then(|step| columns.cell_column(step)).map(|column| column - 1);
            let start = cell + PLACE_GAP;
            words.extend(place.words(start, end.unwrap_or(columns.right_column()) - start));
        }
        words
    }

    /// The row as text, as wide as the grid: the names in their own style, the bars' numbers and the notes
    /// in the one of the other text over the steps.
    pub fn line(&self, columns: &StepColumns<'_>) -> Text {
        let mut line = Text::default();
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
    let notes = chord.is_named().then(|| roll.chord_note_names(chord));
    ChordShown { name: roll.chord_name(chord), notes }
}

impl ChordRowPlace {
    /// The words shown from a column in so many columns: the notes left out where they do not fit, then the bar's
    /// number, and the name cut short where it does not fit alone.
    fn words(&self, start: usize, room: usize) -> Vec<ChordRowWord> {
        let chord = self.chord.as_ref();
        let name = chord.map(|chord| ChordRowWord::from_name(&chord.name));
        let notes = chord.and_then(|chord| chord.notes.as_deref()).map(ChordRowWord::from_detail);
        let bar = self.bar.as_deref().map(ChordRowWord::from_detail);
        let all = vec![bar.clone(), name.clone(), notes];
        let ways = [all, vec![bar.clone(), name.clone()], vec![name.or(bar)]];
        let ways = ways.map(|words| words.into_iter().flatten().collect::<Vec<_>>());
        let width = |words: &[ChordRowWord]| {
            let gaps = words.len().saturating_sub(1) * LABEL_GAP;
            words.iter().map(|word| word.width).sum::<usize>() + gaps
        };
        let fitting = ways.iter().find(|words| width(words) <= room).or(ways.last());
        let mut column = start;
        let place = |word: &ChordRowWord| {
            let placed = word.placed_in(column, room);
            column += placed.width + LABEL_GAP;
            placed
        };
        fitting.into_iter().flatten().map(place).collect()
    }
}
