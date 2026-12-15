// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key on a row of a pattern's steps changes or asks, for every front end: the kind of each row, the acts each
//! kind offers and where, and the edit each act makes of the cursor's step, which the document then makes.

use llamatron_core::data::Data;
use llamatron_core::editing::typed::{typed_length, WholeRange};
use llamatron_math::Rational;
use llamatron_midi::MAX_MIDI_NUMBER;
use llamatron_model::file::constants::file_format::{
    PatternRowWords, CHORD_SYMBOLS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS,
    GATE_LENGTH_CHOICES,
};
use llamatron_model::fundamentals::scale_types::SCALE_TYPES_IN_ORDER;
use llamatron_model::objects::pattern::keyswitches::slot_of_row;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::rows::{plain_data, row_label, MAX_GATE, MIN_DEGREE};
use llamatron_model::objects::setlist::shown::shown_octave;
use llamatron_model::values::note::MAX_OCTAVE;
use llamatron_strings::{errors, messages};

use super::statements::StatementQuestion;
use super::{data_text, described, RowsViewInputs};
use crate::chord_dialog::ChordList;
use crate::document::Document;
use crate::input::key::Key;
use crate::prelude::*;

/// The note a grab puts on a drum's step that has none.
const DRUM_GRAB_NOTE: &str = "C";

/// The kinds of row of a pattern's steps, each with the acts its keys make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Degree,
    Octave,
    Cycle,
    Toggle,
    KeyswitchSlot,
    Chord,
    Gate,
    Number,
    Statement,
}

/// What a key does on a row: step its value down or up, clear it, flip it, put a drum's note by its letter or the first
/// one, type a digit, put or take away a note, choose in the row's picker, or ask its value in a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAct {
    Less,
    More,
    Clear,
    Toggle,
    Note,
    PlaceNote,
    Digit,
    ToggleNote,
    Choose,
    Ask,
}

/// An act on a row, with the key that made it (a drum note's letter, a digit) and the digits typed on the row before.
pub struct RowInput<'a> {
    pub act: RowAct,
    pub key: Key,
    pub typed: &'a str,
}

impl RowInput<'_> {
    /// The letter or digit the key types, as text; empty for a key that types none.
    fn typed_character(&self) -> String {
        self.key.character().map(String::from).unwrap_or_default()
    }
}

/// What an act does to the cursor's step: the rows written, whether its sound is cleared, a statement written, the
/// digits typed so far and whether they continue the last undo step, a refusal, or a question asked first.
#[derive(Default)]
pub struct RowEdit {
    pub writes: Vec<(String, Option<Data>)>,
    pub clear_sound: bool,
    pub statement: Option<(&'static str, Option<Data>)>,
    pub typed: Option<String>,
    pub continues: bool,
    pub refusal: Option<String>,
    pub question: Option<RowQuestion>,
}

/// What a row asks before it changes: a number in a range, a length up to a most, its chord in the Chord dialog, or a
/// part of a statement.
#[derive(Clone, Debug, PartialEq)]
pub enum RowQuestion {
    Number { row: String, title: String, value: i64, lowest: i64, highest: i64 },
    Length { row: String, title: String, value: String, most: Rational },
    Chord { opens_on: ChordList },
    Statement(StatementQuestion),
}

impl RowQuestion {
    /// The edit a text typed in answer makes: the number or the length written to its row, or the statement's part;
    /// refused where the text is no such number or length, or lies outside its bounds.
    pub fn answer(&self, text: &str) -> Result<RowEdit, String> {
        match self {
            RowQuestion::Number { row, lowest, highest, .. } => {
                let range = WholeRange {
                    lowest: *lowest,
                    highest: *highest,
                    refusal: errors::ERR_ROW_OUT_OF_RANGE,
                };
                let number = range.whole(text, row_label(row))?;
                Ok(RowEdit::write(row, Some(Data::whole(number))))
            }
            RowQuestion::Length { row, most, .. } => {
                let length = typed_length(text, *most)?;
                Ok(RowEdit::write(row, Some(Data::text(&length.to_string()))))
            }
            RowQuestion::Statement(statement) => statement.typed(text),
            RowQuestion::Chord { .. } => Ok(RowEdit::default()),
        }
    }
}

impl RowEdit {
    /// An edit writing one row of the step.
    pub fn write(row: &str, value: Option<Data>) -> RowEdit {
        RowEdit { writes: vec![(row.to_string(), value)], ..RowEdit::default() }
    }

    pub(super) fn question(question: RowQuestion) -> RowEdit {
        RowEdit { question: Some(question), ..RowEdit::default() }
    }

    fn clear_step_sound() -> RowEdit {
        RowEdit { clear_sound: true, ..RowEdit::default() }
    }

    /// Whether the edit changes the pattern.
    pub fn changes(&self) -> bool {
        !self.writes.is_empty() || self.clear_sound || self.statement.is_some()
    }
}

impl RowKind {
    /// The kind of a row by its word.
    pub fn of(name: &str) -> RowKind {
        let draw_register =
            DRAW_NOTE_ROWS.iter().chain(DRAW_VELOCITY_ROWS).any(|(_, row)| *row == name);
        let toggled = [
            PatternRowWords::ACCENT,
            PatternRowWords::GLIDE,
            PatternRowWords::TIE,
            PatternRowWords::GRAB,
            PatternRowWords::SLIDE,
            PatternRowWords::BASS_OCTAVE,
        ];
        let cycled = [
            PatternRowWords::ACCIDENTAL,
            PatternRowWords::DOT,
            PatternRowWords::INVERSION,
            PatternRowWords::DOUBLE,
            PatternRowWords::OMIT,
            PatternRowWords::BASS,
        ];
        let chords =
            [PatternRowWords::CHORD, PatternRowWords::TENSION, PatternRowWords::CHORD_SCALE];
        match name {
            _ if name == PatternRowWords::DEGREE => RowKind::Degree,
            _ if name == PatternRowWords::OCTAVE => RowKind::Octave,
            _ if cycled.contains(&name) || draw_register => RowKind::Cycle,
            _ if slot_of_row(name).is_some() => RowKind::KeyswitchSlot,
            _ if toggled.contains(&name) => RowKind::Toggle,
            _ if DRAW_RESET_ROWS.iter().any(|(_, row)| *row == name) => RowKind::Toggle,
            _ if chords.contains(&name) => RowKind::Chord,
            _ if name == PatternRowWords::GATE => RowKind::Gate,
            _ if RowsViewInputs::statement_place(name).is_some() => RowKind::Statement,
            _ => RowKind::Number,
        }
    }
}

/// Whether a step plays a keyswitch's slot.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotState {
    On,
    Off,
}

/// A step of a row.
#[derive(Clone, Copy)]
pub struct RowCell<'a> {
    pub row: &'a str,
    pub step: usize,
}

/// A pattern's rows, as the steps' keys read and change them.
pub struct RowKeys<'a> {
    pub rows: RowsViewInputs<'a>,
}

impl RowKeys<'_> {
    /// Whether an act does anything on a step of a row: none on a cell that can hold no value there, drawn blocked; a
    /// drum's notes by letter and Degree's digits and steps on a melodic pattern, clearing a step that has a note.
    pub fn offers(&self, act: RowAct, place: RowCell<'_>) -> bool {
        if self.rows.blocked(place.row, place.step) {
            return false;
        }
        let is_drum = self.rows.is_drum();
        match (RowKind::of(place.row), act) {
            (RowKind::Degree, RowAct::Note) => is_drum,
            (RowKind::Degree, RowAct::PlaceNote) => is_drum && !self.rows.is_note(place.step),
            (RowKind::Degree, RowAct::Digit | RowAct::Less | RowAct::More | RowAct::ToggleNote) => {
                !is_drum
            }
            (RowKind::Degree, RowAct::Clear) => self.rows.is_note(place.step),
            (RowKind::Octave, RowAct::Digit | RowAct::Less | RowAct::More | RowAct::Clear)
            | (RowKind::Cycle, RowAct::Less | RowAct::More | RowAct::Clear)
            | (RowKind::Toggle | RowKind::KeyswitchSlot, RowAct::Toggle | RowAct::Clear)
            | (
                RowKind::Chord | RowKind::Statement,
                RowAct::Choose | RowAct::Less | RowAct::More | RowAct::Clear,
            )
            | (RowKind::Gate, RowAct::Less | RowAct::More | RowAct::Ask | RowAct::Clear)
            | (
                RowKind::Number,
                RowAct::Digit | RowAct::Less | RowAct::More | RowAct::Ask | RowAct::Clear,
            ) => true,
            _ => false,
        }
    }

    /// What an act does on a step of a row; nothing where the row does not offer it.
    pub fn edit(&self, place: RowCell<'_>, press: &RowInput<'_>) -> RowEdit {
        if !self.offers(press.act, place) {
            return RowEdit::default();
        }
        let RowCell { row, step } = place;
        match (RowKind::of(row), press.act) {
            (_, RowAct::Less) => self.nudge(row, step, -1),
            (_, RowAct::More) => self.nudge(row, step, 1),
            (RowKind::Degree, RowAct::Note) => self.drum_note(step, &press.typed_character()),
            (RowKind::Degree, RowAct::PlaceNote) => self.drum_note(step, DRUM_GRAB_NOTE),
            (RowKind::Degree, RowAct::Digit) => self.type_degree(step, press),
            (RowKind::Degree, RowAct::ToggleNote) => self.toggle_note(step),
            (RowKind::Degree, RowAct::Clear) => RowEdit::clear_step_sound(),
            (RowKind::Octave, RowAct::Digit) => self.type_octave(press),
            (RowKind::Number, RowAct::Digit) => type_number(row, press),
            (RowKind::Toggle, RowAct::Toggle) => self.toggle(row, step),
            (RowKind::Toggle, RowAct::Clear) => RowEdit::write(row, Some(Data::Bool(false))),
            (RowKind::KeyswitchSlot, RowAct::Toggle) => self.toggle_slot(place),
            (RowKind::KeyswitchSlot, RowAct::Clear) => self.turn_slot_off(place),
            (RowKind::Chord, RowAct::Choose) => chord_prompt(row),
            (RowKind::Statement, RowAct::Choose) => self.statement_prompt(place),
            (RowKind::Statement, RowAct::Clear) => self.statement_part(row, step, None),
            (RowKind::Gate, RowAct::Ask) => self.gate_prompt(place),
            (RowKind::Number, RowAct::Ask) => self.number_prompt(place),
            (_, RowAct::Clear) => RowEdit::write(row, None),
            _ => RowEdit::default(),
        }
    }

    fn set_slot(&self, slot: usize, step: usize, state: SlotState) -> RowEdit {
        let mut slots: Vec<i128> = value(self.rows.pattern(), PatternRowWords::KEYSWITCH, step)
            .and_then(Data::as_list)
            .map_or(Vec::new(), |held| held.iter().filter_map(Data::as_whole).collect());
        slots.retain(|each| *each != slot as i128);
        if state == SlotState::On {
            slots.push(slot as i128);
        }
        slots.sort_unstable();
        let written =
            (!slots.is_empty()).then(|| Data::List(slots.into_iter().map(Data::Whole).collect()));
        RowEdit::write(PatternRowWords::KEYSWITCH, written)
    }

    fn drum_note(&self, step: usize, key: &str) -> RowEdit {
        let note = Data::text(&key.to_uppercase());
        self.with_note(step, RowEdit::write(PatternRowWords::DEGREE, Some(note)))
    }

    fn type_degree(&self, step: usize, press: &RowInput<'_>) -> RowEdit {
        let limit = self.rows.degree_limit() as i64;
        let digits = typed_number(press.typed, &press.typed_character(), MIN_DEGREE, limit);
        write_typed(digits, |number| {
            self.with_note(step, RowEdit::write(PatternRowWords::DEGREE, Some(Data::whole(number))))
        })
    }

    fn toggle_note(&self, step: usize) -> RowEdit {
        if self.rows.is_note(step) {
            return RowEdit::clear_step_sound();
        }
        let first = RowEdit::write(PatternRowWords::DEGREE, Some(Data::whole(MIN_DEGREE)));
        self.with_note(step, first)
    }

    /// The octaves a step may be put in, lowest and highest, as the pattern stores them.
    pub fn octave_range() -> (i64, i64) {
        let described = described(PatternRowWords::OCTAVE);
        (described.lowest.unwrap_or(0), described.highest.unwrap_or(MAX_OCTAVE))
    }

    fn type_octave(&self, press: &RowInput<'_>) -> RowEdit {
        let (lowest, highest) = Self::octave_range();
        let shown = |octave| shown_octave(self.rows.setlist(), octave);
        let digits =
            typed_number(press.typed, &press.typed_character(), shown(lowest), shown(highest));
        write_typed(digits, |number| {
            let stored = number - shown(0);
            RowEdit::write(PatternRowWords::OCTAVE, Some(Data::whole(stored)))
        })
    }

    fn toggle_slot(&self, place: RowCell<'_>) -> RowEdit {
        let Some(slot) = slot_of_row(place.row) else {
            return RowEdit::default();
        };
        let state =
            if self.rows.slot_is_on(slot, place.step) { SlotState::Off } else { SlotState::On };
        self.set_slot(slot, place.step, state)
    }

    fn turn_slot_off(&self, place: RowCell<'_>) -> RowEdit {
        let Some(slot) = slot_of_row(place.row) else {
            return RowEdit::default();
        };
        self.set_slot(slot, place.step, SlotState::Off)
    }

    fn gate_prompt(&self, place: RowCell<'_>) -> RowEdit {
        let most = described(place.row)
            .most
            .map_or(Rational::whole(i128::from(MAX_GATE)), |most| Rational::whole(most as i128));
        let shown = value(self.rows.pattern(), place.row, place.step)
            .and_then(Data::as_str)
            .unwrap_or_default()
            .to_string();
        RowEdit::question(RowQuestion::Length {
            row: place.row.to_string(),
            title: messages::MSG_GATE_PROMPT.to_string(),
            value: shown,
            most,
        })
    }

    fn number_prompt(&self, place: RowCell<'_>) -> RowEdit {
        let row = place.row;
        let (lowest, highest) = number_range(row);
        let label = row_label(row).to_string();
        let title = named(
            messages::MSG_NUMBER_PROMPT,
            &[
                (fill::ROW, label.as_str().into()),
                (fill::LOW, lowest.into()),
                (fill::HIGH, highest.into()),
            ],
        );
        let now = value(self.rows.pattern(), row, place.step)
            .and_then(Data::as_whole)
            .map_or(number_default(row), |whole| whole as i64);
        RowEdit::question(RowQuestion::Number {
            row: row.to_string(),
            title,
            value: now,
            lowest,
            highest,
        })
    }

    /// Adds the default octave, and removes a tie, because a step with a note cannot be tied.
    fn with_note(&self, step: usize, mut edit: RowEdit) -> RowEdit {
        if value(self.rows.pattern(), PatternRowWords::TIE, step).is_some_and(|tie| tie.is_true()) {
            edit.writes.push((PatternRowWords::TIE.to_string(), Some(Data::Bool(false))));
        }
        if value(self.rows.pattern(), PatternRowWords::OCTAVE, step).is_none() {
            edit.writes.push((
                PatternRowWords::OCTAVE.to_string(),
                Some(Data::whole(self.rows.default_octave())),
            ));
        }
        edit
    }

    fn toggle(&self, row: &str, step: usize) -> RowEdit {
        let on = value(self.rows.pattern(), row, step).is_some_and(|value| value.is_true());
        let mut edit = RowEdit::default();
        if row == PatternRowWords::GRAB && !on && !self.rows.is_note(step) {
            let note = if self.rows.is_drum() {
                Data::text(DRUM_GRAB_NOTE)
            } else {
                Data::whole(MIN_DEGREE)
            };
            edit = self.with_note(step, RowEdit::write(PatternRowWords::DEGREE, Some(note)));
        }
        edit.writes.push((row.to_string(), Some(Data::Bool(!on))));
        edit
    }

    fn nudge(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let held = value(self.rows.pattern(), row, step).cloned();
        if row == PatternRowWords::DEGREE {
            return self.nudge_degree(step, offset);
        }
        if row == PatternRowWords::OCTAVE {
            let described = described(PatternRowWords::OCTAVE);
            let now = held
                .as_ref()
                .and_then(Data::as_whole)
                .map_or(self.rows.default_octave(), |whole| whole as i64);
            let moved = (now + offset)
                .clamp(described.lowest.unwrap_or(0), described.highest.unwrap_or(MAX_OCTAVE));
            return RowEdit::write(row, Some(Data::whole(moved)));
        }
        if row == PatternRowWords::GATE {
            return RowEdit::write(row, Some(Data::text(&self.next_gate(held.as_ref(), offset))));
        }
        if RowsViewInputs::statement_place(row).is_some() {
            return self.nudge_statement(row, step, offset);
        }
        if row == PatternRowWords::CHORD
            || row == PatternRowWords::TENSION
            || row == PatternRowWords::CHORD_SCALE
        {
            let options = chord_options(row);
            let shown = held.as_ref().map(data_text);
            let place = options
                .iter()
                .position(|option| option.as_ref().map(data_text) == shown)
                .unwrap_or(0) as i64;
            let moved = (place + offset).clamp(0, options.len() as i64 - 1) as usize;
            return RowEdit::write(row, options[moved].clone());
        }
        let described = described(row);
        if !described.choices.is_empty() {
            let mut choices = vec![described.blank];
            choices.extend(described.choices.iter().copied());
            let blank = plain_data(&described.blank);
            let now = held.unwrap_or(blank);
            let place =
                choices.iter().position(|choice| plain_data(choice) == now).unwrap_or(0) as i64;
            let moved = (place + offset).rem_euclid(choices.len() as i64) as usize;
            let chosen = plain_data(&choices[moved]);
            return RowEdit::write(row, (!chosen.is_null()).then_some(chosen));
        }
        let (lowest, highest) = number_range(row);
        let now = held
            .as_ref()
            .and_then(Data::as_whole)
            .map_or(number_default(row), |whole| whole as i64);
        RowEdit::write(row, Some(Data::Whole((now + offset).clamp(lowest, highest) as i128)))
    }

    fn nudge_degree(&self, step: usize, offset: i64) -> RowEdit {
        let Some(size) = self.rows.scale_size() else {
            let now = value(self.rows.pattern(), PatternRowWords::DEGREE, step)
                .and_then(Data::as_i64)
                .unwrap_or(0);
            let moved = (now + offset).clamp(MIN_DEGREE, self.rows.degree_limit() as i64);
            return self.with_note(
                step,
                RowEdit::write(PatternRowWords::DEGREE, Some(Data::whole(moved))),
            );
        };
        let size = size as i64;
        let mut edit = RowEdit::default();
        let degree = match self.rows.shown_degree(step) {
            None => MIN_DEGREE,
            Some(current) => {
                let degree = current + offset;
                let scale = self.rows.scale().unwrap_or_default().to_string();
                if degree > size {
                    edit.refusal = Some(named(
                        errors::ERR_TOP_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    ));
                    size
                } else if degree < MIN_DEGREE {
                    edit.refusal = Some(named(
                        errors::ERR_BOTTOM_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    ));
                    MIN_DEGREE
                } else {
                    degree
                }
            }
        };
        let shift = self.rows.octave_shift(step);
        if shift != 0 {
            let now = value(self.rows.pattern(), PatternRowWords::OCTAVE, step)
                .and_then(Data::as_whole)
                .map_or(self.rows.default_octave(), |whole| whole as i64);
            edit.writes.push((PatternRowWords::OCTAVE.to_string(), Some(Data::whole(now + shift))));
        }
        edit.writes.push((PatternRowWords::DEGREE.to_string(), Some(Data::whole(degree))));
        // The octave above must not be replaced with the default one.
        let mut filled = self.with_note(step, RowEdit::default());
        filled.writes.retain(|(row, _)| !(row == PatternRowWords::OCTAVE && shift != 0));
        edit.writes.extend(filled.writes);
        edit
    }

    fn next_gate(&self, held: Option<&Data>, offset: i64) -> String {
        let step = self.rows.setlist().pattern_step_size(self.rows.pattern());
        let now =
            held.and_then(Data::as_str).and_then(|text| Rational::parse(text).ok()).unwrap_or(step);
        let lengths: Vec<Rational> =
            GATE_LENGTH_CHOICES.iter().filter_map(|length| Rational::parse(length).ok()).collect();
        let chosen = if offset > 0 {
            lengths
                .iter()
                .find(|length| **length > now)
                .copied()
                .unwrap_or(lengths[lengths.len() - 1])
        } else {
            lengths.iter().rev().find(|length| **length < now).copied().unwrap_or(lengths[0])
        };
        chosen.to_string()
    }
}

fn chord_prompt(row: &str) -> RowEdit {
    let opens_on = match row {
        _ if row == PatternRowWords::TENSION => ChordList::Tension,
        _ if row == PatternRowWords::CHORD_SCALE => ChordList::Scale,
        _ => ChordList::Quality,
    };
    RowEdit::question(RowQuestion::Chord { opens_on })
}

fn type_number(row: &str, press: &RowInput<'_>) -> RowEdit {
    let (lowest, highest) = number_range(row);
    let digits = typed_number(press.typed, &press.typed_character(), lowest, highest);
    write_typed(digits, |number| RowEdit::write(row, Some(Data::whole(number))))
}

fn number_range(row: &str) -> (i64, i64) {
    let described = described(row);
    (described.lowest.unwrap_or(0), described.highest.unwrap_or(MAX_MIDI_NUMBER))
}

fn number_default(row: &str) -> i64 {
    match described(row).default.as_ref().map(plain_data) {
        Some(Data::Whole(whole)) => whole as i64,
        _ => 0,
    }
}

fn chord_options(row: &str) -> Vec<Option<Data>> {
    let mut options = vec![None];
    if row == PatternRowWords::CHORD {
        options.extend(CHORD_SYMBOLS.iter().map(|symbol| {
            Some(symbol.parse::<i128>().map_or_else(|_| Data::text(symbol), Data::Whole))
        }));
    } else if row == PatternRowWords::TENSION {
        options.extend(
            described(row)
                .choices
                .iter()
                .map(|tension| Some(Data::List(vec![plain_data(tension)]))),
        );
    } else {
        options.extend(SCALE_TYPES_IN_ORDER.iter().map(|kind| Some(Data::text(kind))));
    }
    options
}

fn write_typed(digits: TypedNumber, write: impl FnOnce(i64) -> RowEdit) -> RowEdit {
    let Some(number) = digits.number else {
        return RowEdit { typed: Some(String::new()), ..RowEdit::default() };
    };
    let mut edit = write(number);
    edit.typed = Some(digits.text);
    edit.continues = digits.continues;
    edit
}

struct TypedNumber {
    number: Option<i64>,
    text: String,
    continues: bool,
}

fn typed_number(typed: &str, digit: &str, lowest: i64, highest: i64) -> TypedNumber {
    for text in [format!("{typed}{digit}"), digit.to_string()] {
        if let Ok(number) = text.parse::<i64>() {
            if (lowest..=highest).contains(&number) {
                let continues = !typed.is_empty() && text != digit;
                return TypedNumber { number: Some(number), text, continues };
            }
        }
    }
    TypedNumber { number: None, text: String::new(), continues: false }
}

impl Document {
    /// Makes a row's edit of a pattern's step, as one change: its sound cleared, its rows written, its statement
    /// written; refused, the pattern as it was, where the pattern refuses any part.
    pub fn make_row_edit(&mut self, name: &str, step: usize, edit: &RowEdit) -> Result<(), String> {
        self.change_pattern(name, |pattern| {
            if edit.clear_sound {
                pattern.clear_sound(step).map_err(|problem| problem.error.into_message())?;
            }
            for (row, value) in &edit.writes {
                pattern
                    .set_value(row, step, value.clone())
                    .map_err(|problem| problem.error.into_message())?;
            }
            if let Some((kind, statement)) = &edit.statement {
                pattern
                    .set_statement(kind, step, statement.as_ref())
                    .map_err(|problem| problem.error.into_message())?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
#[path = "edits_tests.rs"]
mod tests;
