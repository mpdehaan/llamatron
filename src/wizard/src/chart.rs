// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chart: one plan of the song that every player reads (WIZ-56). It is written in one order, each step reading only
//! the steps before it: the frame (tempo and key), the loops, the main idea over the chorus's first chords, then each
//! section of the form with its chords, a chord to a bar, and its tune.

use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::file_format::SectionKind;

use crate::draws::{Draws, Source};
use crate::form::FORM;
use crate::harmony::{chords_of, Loops};
use crate::key_choice::{place_peak, Placement};
use crate::main_idea::{choose_main_idea, MainIdea};
use crate::melody::tune_of;
use crate::subgenre::{KickBar, Subgenre};

/// The bars the main idea spans.
const MAIN_IDEA_BARS: usize = 2;

/// The kind of a section of the song, which says the section's job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Intro,
    Verse,
    Chorus,
    Ending,
}

impl Part {
    /// The kind of section a scene of this part is marked as.
    pub fn section_kind(self) -> &'static str {
        match self {
            Part::Intro => SectionKind::INTRO,
            Part::Verse => SectionKind::VERSE,
            Part::Chorus => SectionKind::CHORUS,
            Part::Ending => SectionKind::ENDING,
        }
    }
}

/// A section of the song: its part, which statement of that part it is (counted from 1), and its chords, a bar each.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub part: Part,
    pub number: i64,
    pub chords: Vec<Numeral>,
    /// The section's tune, each note placed from the section's start.
    pub tune: Vec<TuneNote>,
}

impl Section {
    pub fn bars(&self) -> usize {
        self.chords.len()
    }
}

/// What a person chose, or left to the subgenre: the subgenre, the seed, and a key and a tempo where given.
pub struct Choices {
    pub subgenre: &'static Subgenre,
    pub seed: i64,
    pub key: Option<&'static str>,
    pub tempo: Option<i64>,
}

/// The tempo and key the whole song keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub tempo: i64,
    pub key: &'static str,
}

/// The song's plan.
pub struct Chart {
    pub subgenre: &'static Subgenre,
    pub frame: Frame,
    pub kick_bar: &'static KickBar,
    pub main_idea: MainIdea,
    pub sections: Vec<Section>,
}

impl Chart {
    /// The chart of a song, written from the choices: the same choices give the same chart.
    pub fn write(choices: &Choices) -> Chart {
        let draws = Draws::new(choices.seed);
        let subgenre = choices.subgenre;
        let loops = loops_of(subgenre, &draws);
        let kick_bar = subgenre.kick_bars.draw(&mut draws.from(Source::KickBar));
        let written = choose_main_idea(&loops.chorus[..MAIN_IDEA_BARS], &draws);
        let placement = placement_of(choices, &written, &draws);
        let main_idea = MainIdea {
            notes: moved(&written.notes, placement.steps()),
        };
        let mut sections = sections_of(&loops, &written, &draws);
        for section in &mut sections {
            section.tune = moved(&section.tune, placement.steps());
        }
        Chart {
            subgenre,
            frame: Frame {
                tempo: tempo_of(choices, &draws),
                key: placement.key,
            },
            kick_bar,
            main_idea,
            sections,
        }
    }

    /// The song's length in bars.
    pub fn bars(&self) -> usize {
        self.sections.iter().map(Section::bars).sum()
    }
}

/// The key, and the octaves the tune moves by, that put the main idea's peak in the singer's high window.
fn placement_of(choices: &Choices, written: &MainIdea, draws: &Draws) -> Placement {
    let peak = written
        .notes
        .iter()
        .map(|note| note.step)
        .max()
        .unwrap_or(0);
    place_peak(
        choices.subgenre,
        choices.key,
        peak,
        &mut draws.from(Source::Key),
    )
}

/// The verse's and the chorus's loops, drawn from the subgenre's, and the chord that sets the chorus up.
fn loops_of(subgenre: &'static Subgenre, draws: &Draws) -> Loops {
    Loops {
        verse: subgenre
            .verse_loops
            .draw(&mut draws.from(Source::VerseLoop)),
        chorus: subgenre
            .chorus_loops
            .draw(&mut draws.from(Source::ChorusLoop)),
        approach: subgenre.approach_into_chorus,
    }
}

/// The person's tempo where given, otherwise drawn from the subgenre's.
fn tempo_of(choices: &Choices, draws: &Draws) -> i64 {
    let band = &choices.subgenre.tempo;
    choices.tempo.unwrap_or_else(|| {
        let drawn = draws
            .from(Source::Tempo)
            .randint(i128::from(band.slowest), i128::from(band.fastest));
        drawn as i64
    })
}

/// Notes moved by a number of scale steps.
fn moved(notes: &[TuneNote], steps: i64) -> Vec<TuneNote> {
    notes
        .iter()
        .map(|note| TuneNote {
            step: note.step + steps,
            ..*note
        })
        .collect()
}

/// Every section of the form, in order, each numbered among its part's and given its chords and its tune.
fn sections_of(loops: &Loops, main_idea: &MainIdea, draws: &Draws) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for (place, (part, bars)) in FORM.iter().enumerate() {
        let next = FORM.get(place + 1).map(|(next, _)| *next);
        let number = sections
            .iter()
            .filter(|section| section.part == *part)
            .count() as i64
            + 1;
        let chords = chords_of(*part, *bars, next, loops);
        let tune = tune_of(*part, &chords, main_idea, draws);
        sections.push(Section {
            part: *part,
            number,
            chords,
            tune,
        });
    }
    sections
}
