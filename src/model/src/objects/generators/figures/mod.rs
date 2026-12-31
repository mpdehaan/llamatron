// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The figures of the keys/band styles: a style is a variant of `AccompanimentStyle` and a row in the file of its
//! player. The rhythms and notes come from the catalog in `.claude/notes/music_theory/ACCOMPANIMENT.md`.

mod bass;
mod constants;
mod horns;
mod keyboard;
mod lead;
mod texts;
pub mod voices;

use std::sync::LazyLock;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use crate::file::constants::file_format::AccompanimentStyle;
use crate::objects::choices::figure::{LeadIn, Subdivision};
use crate::objects::generators::figures::texts::{
    MSG_BASS_HEADING, MSG_HORNS_HEADING, MSG_KEYBOARD_HEADING, MSG_LEAD_HEADING,
};
use crate::objects::generators::figures::voices::{FigureStrike, EIGHTH, TICKS_A_WHOLE_NOTE};
use crate::objects::naming::name_order;

/// The style's word in a set file, and its name on a page.
pub type FigureName = (&'static str, &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FigurePart {
    Chords,
    Line,
}

/// Where the bars of a figure longer than one bar are counted from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FigureStart {
    Clip,
    Chord,
}

/// Where the notes that the chord does not have come from. From the chord, none is a half step from one of its notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToneSource {
    Key,
    Chord,
}

#[derive(Clone, Copy, Debug)]
pub enum FigureNotes {
    Strikes(&'static [FigureStrike]),
    FirstBars,
}

/// `lasts` is the length of each note of the lead-in, in ticks.
#[derive(Clone, Copy, Debug)]
pub struct FigureLeadIn {
    pub kind: LeadIn,
    pub lasts: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct StyleFigure {
    pub style: AccompanimentStyle,
    name: FigureName,
    pub part: FigurePart,
    pub bars: i64,
    pub grid: Subdivision,
    pub lead_in: FigureLeadIn,
    pub start: FigureStart,
    pub tones: ToneSource,
    pub notes: FigureNotes,
}

impl StyleFigure {
    const fn new(
        style: AccompanimentStyle,
        name: FigureName,
        part: FigurePart,
        strikes: &'static [FigureStrike],
    ) -> StyleFigure {
        StyleFigure {
            style,
            name,
            part,
            bars: 1,
            grid: Subdivision::Eighths,
            lead_in: FigureLeadIn { kind: LeadIn::Off, lasts: EIGHTH },
            start: FigureStart::Clip,
            tones: ToneSource::Chord,
            notes: FigureNotes::Strikes(strikes),
        }
    }

    const fn over_bars(self, bars: i64) -> StyleFigure {
        StyleFigure { bars, ..self }
    }

    const fn on_grid(self, grid: Subdivision) -> StyleFigure {
        let lasts = TICKS_A_WHOLE_NOTE / grid.steps_a_whole_note();
        StyleFigure { grid, lead_in: FigureLeadIn { lasts, ..self.lead_in }, ..self }
    }

    const fn leading_in(self, kind: LeadIn, lasts: i64) -> StyleFigure {
        StyleFigure { lead_in: FigureLeadIn { kind, lasts }, ..self }
    }

    const fn starting_with_chord(self) -> StyleFigure {
        StyleFigure { start: FigureStart::Chord, ..self }
    }

    const fn with_tones_of_key(self) -> StyleFigure {
        StyleFigure { tones: ToneSource::Key, ..self }
    }

    const fn repeating_first_bars(self) -> StyleFigure {
        StyleFigure { notes: FigureNotes::FirstBars, ..self }
    }

    pub fn is_first_bars(&self) -> bool {
        matches!(self.notes, FigureNotes::FirstBars)
    }
}

const fn chords(
    style: AccompanimentStyle,
    name: FigureName,
    strikes: &'static [FigureStrike],
) -> StyleFigure {
    StyleFigure::new(style, name, FigurePart::Chords, strikes)
}

const fn line(
    style: AccompanimentStyle,
    name: FigureName,
    strikes: &'static [FigureStrike],
) -> StyleFigure {
    StyleFigure::new(style, name, FigurePart::Line, strikes)
}

struct FigureGroup {
    heading: &'static str,
    figures: &'static [StyleFigure],
}

const FIGURE_GROUPS: &[FigureGroup] = &[
    FigureGroup { heading: MSG_KEYBOARD_HEADING, figures: keyboard::FIGURES },
    FigureGroup { heading: MSG_BASS_HEADING, figures: bass::FIGURES },
    FigureGroup { heading: MSG_HORNS_HEADING, figures: horns::FIGURES },
    FigureGroup { heading: MSG_LEAD_HEADING, figures: lead::FIGURES },
];

const FIGURE_COUNT: usize = count_of_figures();

const fn count_of_figures() -> usize {
    let mut count = 0;
    let mut group = 0;
    while group < FIGURE_GROUPS.len() {
        count += FIGURE_GROUPS[group].figures.len();
        group += 1;
    }
    count
}

static FIGURES: [StyleFigure; FIGURE_COUNT] = all_figures();

const fn all_figures() -> [StyleFigure; FIGURE_COUNT] {
    let mut all = [FIGURE_GROUPS[0].figures[0]; FIGURE_COUNT];
    let (mut count, mut group) = (0, 0);
    while group < FIGURE_GROUPS.len() {
        let mut place = 0;
        while place < FIGURE_GROUPS[group].figures.len() {
            all[count] = FIGURE_GROUPS[group].figures[place];
            count += 1;
            place += 1;
        }
        group += 1;
    }
    all
}

const fn styles() -> [AccompanimentStyle; FIGURE_COUNT] {
    let figures = all_figures();
    let mut styles = [figures[0].style; FIGURE_COUNT];
    let mut place = 0;
    while place < FIGURE_COUNT {
        styles[place] = figures[place].style;
        place += 1;
    }
    styles
}

const fn words() -> [&'static str; FIGURE_COUNT] {
    let figures = all_figures();
    let mut words = [figures[0].name.0; FIGURE_COUNT];
    let mut place = 0;
    while place < FIGURE_COUNT {
        words[place] = figures[place].name.0;
        place += 1;
    }
    words
}

const fn names() -> [FigureName; FIGURE_COUNT] {
    let figures = all_figures();
    let mut names = [figures[0].name; FIGURE_COUNT];
    let mut place = 0;
    while place < FIGURE_COUNT {
        names[place] = figures[place].name;
        place += 1;
    }
    names
}

pub(crate) static STYLE_NAMES: &[FigureName] = &names();

impl ClosedSet for AccompanimentStyle {
    const ALL: &'static [AccompanimentStyle] = &styles();
    const WORDS: &'static [&'static str] = &words();
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

pub fn figure_of(style: AccompanimentStyle) -> &'static StyleFigure {
    &FIGURES[style.index()]
}

/// The styles under the heading of their player, by name. Each key press reads the list, so it is sorted only once.
pub(crate) static STYLE_CHOICES: LazyLock<Vec<LabeledChoice>> = LazyLock::new(|| {
    let choices_of = |group: &FigureGroup| {
        let mut names: Vec<FigureName> = group.figures.iter().map(|figure| figure.name).collect();
        names.sort_by_key(|(_, shown)| name_order(shown));
        let heading = Some(group.heading);
        let choice =
            |(word, shown): FigureName| LabeledChoice::word(word, shown.to_string()).under(heading);
        names.into_iter().map(choice).collect::<Vec<LabeledChoice>>()
    };
    FIGURE_GROUPS.iter().flat_map(choices_of).collect()
});
