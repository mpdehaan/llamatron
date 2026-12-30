// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern step's chord in the Chord dialog: the dialog opened on it, a choice of it in words, and a choice written
//! to the step's chord rows.

use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet;
use llamatron_document::Document;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::{PatternRowWords, CHORD_SYMBOLS};
use llamatron_model::fundamentals::chord_text::{ChordInWords, ChordScale};
use llamatron_model::objects::choices::note_doubling::NoteDoubling;
use llamatron_model::objects::choices::written_chord::chord_said;
use llamatron_model::objects::pattern::chord_tones::{chord_symbol_data, value_text};
use llamatron_model::objects::pattern::notes::{pattern_chord_scale, value};
use llamatron_model::objects::pattern::rows::INVERSIONS;
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite, WRITE_STEP};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_strings::{fill, marks, messages, named};

use crate::chord_dialog::{ChordChoice, ChordOffer, ChordPicker};
use crate::set_session::SetSession;

impl ChordChoice {
    /// The choice as written to a step's chord rows, each with its part of the choice.
    pub fn step_rows(&self) -> StepRows {
        let quality = self.quality.as_ref();
        let symbol = quality.map(|symbol| chord_symbol_data(symbol));
        let tensions = quality.and(self.tensions.as_ref()).map(|tensions| {
            Data::List(tensions.iter().map(|tension| Data::text(tension)).collect())
        });
        let writes = [
            (PatternRowWords::CHORD, symbol),
            (PatternRowWords::TENSION, tensions),
            (PatternRowWords::INVERSION, quality.and(self.inversion).map(Data::whole)),
            (PatternRowWords::CHORD_SCALE, self.kind.as_ref().map(|kind| Data::text(kind))),
            (PatternRowWords::DOUBLE, self.doubling.as_ref().map(|doubling| Data::text(doubling))),
        ];
        let writes = writes.into_iter().map(|(row, value)| (row.to_string(), value)).collect();
        StepRows { writes, ..StepRows::default() }
    }
}

/// The step whose chord the Chord dialog picks, by its place from 0 in a pattern, by the pattern's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordStep {
    pub pattern: String,
    pub step: usize,
}

impl ChordStep {
    /// The dialog on the step's chord, its cursor on a list; none where the set has no such pattern.
    pub(super) fn picker(&self, document: &Document, opens_on: ChordList) -> Option<ChordPicker> {
        let pattern = document.setlist().pattern(&self.pattern)?;
        let offer = step_offer(&self.pattern, self.step);
        Some(ChordPicker::new(offer, step_choice(pattern, self.step), opens_on))
    }

    /// A choice of the step's chord in words.
    pub fn words(&self, document: &Document, choice: &ChordChoice) -> ChordInWords {
        let pattern = document.setlist().pattern(&self.pattern);
        let row = |row: &str| pattern.and_then(|pattern| value(pattern, row, self.step));
        let degree = row(PatternRowWords::DEGREE).and_then(Data::as_whole);
        let accidental = row(PatternRowWords::ACCIDENTAL).and_then(Data::as_str);
        ChordInWords {
            scale: known_chord_scale(document, &self.pattern).filter(|_| degree.is_some()),
            degree: degree.unwrap_or(1) as i64,
            accidental: accidental.map(str::to_string),
            kind: choice.kind.clone(),
            symbol: choice.quality.clone(),
            tensions: choice.tensions.clone().unwrap_or_default(),
            doubling: choice.doubling.clone(),
        }
    }

    /// Write a choice to the step's chord rows. A choice the lists offer is one the step takes, so nothing is refused.
    pub(super) fn write(&self, session: &mut SetSession, choice: &ChordChoice) {
        let (name, step) = (self.pattern.clone(), self.step);
        let write = StepWrite { name, step, rows: choice.step_rows() };
        session.run(&WRITE_STEP, Request::new(Target::Step(write)));
    }
}

/// What the dialog offers for a step of a pattern: every chord symbol after the single note, and every inversion and
/// doubling after none.
fn step_offer(name: &str, step: usize) -> ChordOffer {
    let mut qualities = vec![None];
    qualities.extend(CHORD_SYMBOLS.iter().map(|symbol| Some(symbol.to_string())));
    let mut quality_names = vec![messages::MSG_QUALITY_SINGLE_NOTE.to_string()];
    quality_names.extend(CHORD_SYMBOLS.iter().map(|symbol| {
        let said = chord_said(symbol);
        named(
            marks::MSG_CHORD_SYMBOL_NAMED,
            &[(fill::SYMBOL, (*symbol).into()), (fill::NAME, said.into())],
        )
    }));
    let mut inversions = vec![None];
    inversions.extend(INVERSIONS.iter().map(|inversion| Some(*inversion)));
    let mut doublings = vec![None];
    doublings.extend(NoteDoubling::WORDS.iter().map(|doubling| Some(doubling.to_string())));
    let where_ = named(
        messages::MSG_CHORD_OF_STEP,
        &[(fill::STEP, (step + 1).into()), (fill::PATTERN, name.into())],
    );
    ChordOffer {
        title: named(messages::MSG_CHORD_DIALOG_TITLE, &[(fill::WHERE, where_.as_str().into())]),
        qualities,
        quality_names,
        inversions,
        doublings,
    }
}

/// The chord a step of a pattern holds.
fn step_choice(pattern: &Pattern, step: usize) -> ChordChoice {
    let tensions = value(pattern, PatternRowWords::TENSION, step).and_then(Data::as_list);
    ChordChoice {
        quality: value_text(pattern, PatternRowWords::CHORD, step),
        inversion: value(pattern, PatternRowWords::INVERSION, step).and_then(Data::as_i64),
        tensions: tensions.map(|tensions| {
            tensions.iter().filter_map(|tension| tension.as_str().map(str::to_string)).collect()
        }),
        kind: value_text(pattern, PatternRowWords::CHORD_SCALE, step),
        doubling: value_text(pattern, PatternRowWords::DOUBLE, step),
    }
}

/// The scale a melodic pattern's chords are spelled in, where it is known.
fn known_chord_scale(document: &Document, name: &str) -> Option<ChordScale> {
    let setlist = document.setlist();
    if setlist.pattern(name).is_none_or(Pattern::is_drum) {
        return None;
    }
    pattern_chord_scale(setlist, document.song(), name)
}
