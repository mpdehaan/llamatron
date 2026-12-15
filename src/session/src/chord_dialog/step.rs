// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern step's chord in the Chord dialog: the dialog opened on it, the sentences and keyboard saying a choice of
//! it, and a choice written to the step's chord rows.

use llamatron_core::data::Data;
use llamatron_drawing::keyboard::{chord_keys, Keyboard, KeyboardView};
use llamatron_drawing::text::Text;
use llamatron_engine::realizer::scene_notes::chord_scale;
use llamatron_model::file::constants::file_format::{PatternRowWords, CHORD_SYMBOLS, DOUBLINGS};
use llamatron_model::fundamentals::chord_text::{ChordInWords, ChordScale};
use llamatron_model::objects::choices::written_chord::chord_said;
use llamatron_model::objects::pattern::notes::{
    scale_half_steps, scale_root, scales_of_pattern, value,
};
use llamatron_model::objects::pattern::rows::INVERSIONS;
use llamatron_model::objects::pattern::Pattern;
use llamatron_strings::{marks, messages};

use crate::chord_dialog::{ChordChoice, ChordList, ChordOffer, ChordPicker};
use crate::document::Document;
use crate::prelude::*;

/// The rows a step's chord is written to.
const CHORD_ROWS: usize = 5;

/// The chord rows of a step, each with the part of a choice written to it.
fn chord_rows(choice: &ChordChoice) -> [(&'static str, Option<Data>); CHORD_ROWS] {
    let quality = choice.quality.as_ref();
    let symbol = quality
        .map(|symbol| symbol.parse::<i128>().map_or_else(|_| Data::text(symbol), Data::Whole));
    let tensions = quality
        .and(choice.tensions.as_ref())
        .map(|tensions| Data::List(tensions.iter().map(|tension| Data::text(tension)).collect()));
    [
        (PatternRowWords::CHORD, symbol),
        (PatternRowWords::TENSION, tensions),
        (PatternRowWords::INVERSION, quality.and(choice.inversion).map(Data::whole)),
        (PatternRowWords::CHORD_SCALE, choice.kind.as_ref().map(|kind| Data::text(kind))),
        (PatternRowWords::DOUBLE, choice.doubling.as_ref().map(|doubling| Data::text(doubling))),
    ]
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
    doublings.extend(DOUBLINGS.iter().map(|doubling| Some(doubling.to_string())));
    let where_ = named(
        messages::MSG_CHORD_OF_STEP,
        &[(fill::STEP, (step + 1).into()), (fill::PATTERN, name.into())],
    );
    ChordOffer {
        title: named(messages::MSG_CHORD_DIALOG_TITLE, &[(fill::WHERE, where_.as_str().into())]),
        qualities,
        quality_names,
        inversions,
        doublings: Some(doublings),
    }
}

/// The chord a step of a pattern holds.
fn step_choice(pattern: &Pattern, step: usize) -> ChordChoice {
    let text_of = |row: &str| match value(pattern, row, step) {
        Some(Data::Text(text)) => Some(text.clone()),
        Some(Data::Whole(whole)) => Some(whole.to_string()),
        _ => None,
    };
    let tensions = value(pattern, PatternRowWords::TENSION, step).and_then(Data::as_list);
    ChordChoice {
        quality: text_of(PatternRowWords::CHORD),
        inversion: value(pattern, PatternRowWords::INVERSION, step).and_then(Data::as_i64),
        tensions: tensions.map(|tensions| {
            tensions.iter().filter_map(|tension| tension.as_str().map(str::to_string)).collect()
        }),
        kind: text_of(PatternRowWords::CHORD_SCALE),
        doubling: text_of(PatternRowWords::DOUBLE),
    }
}

impl Document {
    /// The Chord dialog on a step of a pattern, its cursor on a list; none where the set holds no such pattern.
    pub fn step_chord_dialog(
        &self,
        name: &str,
        step: usize,
        opens_on: ChordList,
    ) -> Option<ChordPicker> {
        let pattern = self.setlist().pattern(name)?;
        Some(ChordPicker::new(step_offer(name, step), step_choice(pattern, step), opens_on))
    }

    /// The scale a melodic pattern's chords are spelled in, where it is known.
    fn known_chord_scale(&self, name: &str) -> Option<ChordScale> {
        let setlist = self.setlist();
        if setlist.pattern(name).is_none_or(Pattern::is_drum) {
            return None;
        }
        let scale = scales_of_pattern(setlist, self.song(), name).first().cloned()?;
        chord_scale(setlist, &scale)
    }

    /// A choice of a step's chord in words.
    pub fn step_chord_words(&self, name: &str, step: usize, choice: &ChordChoice) -> ChordInWords {
        let pattern = self.setlist().pattern(name);
        let row = |row: &str| pattern.and_then(|pattern| value(pattern, row, step));
        let degree = row(PatternRowWords::DEGREE).and_then(Data::as_whole);
        let accidental =
            row(PatternRowWords::ACCIDENTAL).and_then(Data::as_str).map(str::to_string);
        ChordInWords {
            scale: self.known_chord_scale(name).filter(|_| degree.is_some()),
            degree: degree.unwrap_or(1) as i64,
            accidental,
            kind: choice.kind.clone(),
            symbol: choice.quality.clone(),
            tensions: choice.tensions.clone().unwrap_or_default(),
            own_degree: None,
            single_note: true,
            doubling: choice.doubling.clone(),
        }
    }

    /// The keyboard holding a choice of a step's chord, on a melodic pattern of one scale; none on any other, or where
    /// the choice names no notes.
    pub fn step_chord_keyboard(
        &self,
        name: &str,
        step: usize,
        choice: &ChordChoice,
    ) -> Option<Vec<Text>> {
        let setlist = self.setlist();
        if setlist.pattern(name).is_none_or(Pattern::is_drum) {
            return None;
        }
        let [scale]: [_; 1] = scales_of_pattern(setlist, self.song(), name).try_into().ok()?;
        let names = self.step_chord_words(name, step, choice).note_names();
        if names.is_empty() {
            return None;
        }
        let inversion =
            choice.quality.as_ref().and(choice.inversion).map(|inversion| inversion as usize);
        let keyboard = Keyboard {
            root: scale_root(setlist, &scale),
            half_steps: scale_half_steps(setlist, &scale),
            chord: chord_keys(&names, inversion, choice.doubling.as_deref()),
        };
        Some(KeyboardView { rows: keyboard.rows() }.lines())
    }

    /// A choice written to a step's chord rows; refused, the pattern as it was, where a row refuses its part.
    pub fn write_step_chord(
        &mut self,
        name: &str,
        step: usize,
        choice: &ChordChoice,
    ) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            for (row, written) in chord_rows(choice) {
                let stored = pattern.set_value(row, step, written);
                stored.map_err(|problem| problem.error.into_message())?;
            }
            Ok(())
        })
    }
}
