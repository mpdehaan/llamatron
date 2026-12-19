// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key on a row of a pattern's steps changes or asks, for every front end: the kind of each row, the acts each
//! kind offers and where, the edit each act makes of the cursor's step, which the model's write of a step makes, and
//! the dialog a question asks with the edit its answer makes.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::{typed_length, WholeRange};
use llamatron_math::Rational;
use llamatron_midi::MAX_MIDI_NUMBER;
use llamatron_strings::{errors, fill, messages, named};

use super::statements::StatementQuestion;
use super::{data_text, described, PatternRows};
use crate::commands::dialog::{Answer, Check, ChoiceRow, Dialog};
use crate::file::constants::file_format::{PatternRowWords, CHORD_SYMBOLS, GATE_LENGTH_CHOICES};
use crate::fundamentals::scale_types::SCALE_TYPES_IN_ORDER;
use crate::objects::pattern::keyswitches::slot_of_row;
use crate::objects::pattern::notes::value;
use crate::objects::pattern::rows::{plain_data, row_label, Plain, RowKind, MAX_GATE, MIN_DEGREE};
use crate::objects::pattern::step_rows::StepRows;
use crate::objects::setlist::shown::shown_octave;
use crate::pages::chord_lists::ChordList;
use crate::values::note::MAX_OCTAVE;

/// The note a grab puts on a drum's step that has none.
const DRUM_GRAB_NOTE: &str = "C";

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

/// An act on a row, with the character of the key that made it (a drum note's letter, a digit), none for a key that
/// types none or a click, and the digits typed on the row before.
pub struct RowInput<'a> {
    pub act: RowAct,
    pub character: Option<char>,
    pub typed: &'a str,
}

impl RowInput<'_> {
    /// The letter or digit the key types, as text; empty for a key that types none.
    fn typed_character(&self) -> String {
        self.character.map(String::from).unwrap_or_default()
    }
}

/// What an act does to the cursor's step: what is written to its rows, the digits typed so far and whether they
/// continue the last undo step, a refusal, or a question asked first.
#[derive(Default)]
pub struct RowEdit {
    pub rows: StepRows,
    pub typed: Option<String>,
    pub continues: bool,
    pub refusal: Option<Refused>,
    pub question: Option<RowQuestion>,
}

/// What a row asks before it changes: a number in a range, a length up to a most, one of its choices in a picker, its
/// chord in the Chord dialog, or a part of a statement.
#[derive(Clone, Debug, PartialEq)]
pub enum RowQuestion {
    Number(NumberQuestion),
    Length { row: String, title: String, value: String, most: Rational },
    Choice(ChoiceQuestion),
    Chord { opens_on: ChordList },
    Statement(StatementQuestion),
}

/// A number a row asks: its title, its value and bounds as the row shows them, how much more the shown number is than
/// the stored one (an Octave numbered by the set's labels), and the rows written with it (a note's default octave).
#[derive(Clone, Debug, PartialEq)]
pub struct NumberQuestion {
    pub row: String,
    pub title: String,
    pub value: i64,
    pub lowest: i64,
    pub highest: i64,
    pub shown_offset: i64,
    pub alongside: Vec<(String, Option<Data>)>,
}

/// One of a row's choices asked in a picker: its title, the values in their order (a blank one first, as it is
/// stored), each as its cell shows it, and the place of the value the step holds.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceQuestion {
    pub row: String,
    pub title: String,
    pub choices: Vec<Data>,
    pub shown: Vec<String>,
    pub current: usize,
}

impl ChoiceQuestion {
    /// The edit the choice at a place in the picker makes.
    pub fn chosen(&self, place: usize) -> RowEdit {
        RowEdit::write(&self.row, self.choices.get(place).and_then(stored_choice))
    }
}

impl RowQuestion {
    /// The edit a text typed in answer makes: the number or the length written to its row, or the statement's part;
    /// refused where the text is no such number or length, or lies outside its bounds.
    fn answer(&self, text: &str) -> Result<RowEdit, Refused> {
        match self {
            RowQuestion::Number(asked) => {
                let range = WholeRange {
                    lowest: asked.lowest,
                    highest: asked.highest,
                    refusal: errors::ERR_ROW_OUT_OF_RANGE,
                };
                let number = range.whole(text, row_label(&asked.row))?;
                let stored = Data::whole(number - asked.shown_offset);
                let mut edit = RowEdit::write(&asked.row, Some(stored));
                edit.rows.writes.extend(asked.alongside.iter().cloned());
                Ok(edit)
            }
            RowQuestion::Length { row, most, .. } => {
                let length = typed_length(text, *most)?;
                Ok(RowEdit::write(row, Some(Data::text(&length.to_string()))))
            }
            RowQuestion::Statement(statement) => statement.typed(text),
            RowQuestion::Choice(_) | RowQuestion::Chord { .. } => Ok(RowEdit::default()),
        }
    }

    /// The dialog the question asks: a number or a length in a box holding its value, a row's choice in a picker, a
    /// statement's part in a picker or in a box; none for a chord, which the Chord dialog asks.
    pub fn prompt(&self) -> Option<Dialog> {
        let text_prompt = |title: &str, first_text: String| {
            Dialog::text_input(title.to_string(), first_text, Check::Text)
        };
        match self {
            RowQuestion::Number(asked) => Some(text_prompt(&asked.title, asked.value.to_string())),
            RowQuestion::Length { title, value, .. } => Some(text_prompt(title, value.clone())),
            RowQuestion::Choice(asked) => {
                Some(choice_prompt(&asked.title, asked.shown.clone(), asked.current))
            }
            RowQuestion::Statement(statement) if statement.choices.is_some() => {
                Some(choice_prompt(
                    &statement.title,
                    statement.shown_choices(),
                    statement.current_place(),
                ))
            }
            RowQuestion::Statement(statement) => {
                Some(text_prompt(&statement.title, statement.current_text()))
            }
            RowQuestion::Chord { .. } => None,
        }
    }

    /// The edit an answer to its prompt makes: the row's value or the statement's part chosen by its place, or the
    /// text typed; refused where the text is no such number or length, or lies outside its bounds.
    pub fn answered(&self, answer: &Answer) -> Result<RowEdit, Refused> {
        match (self, answer) {
            (RowQuestion::Statement(statement), Answer::Number(at)) => {
                Ok(statement.chosen(usize::try_from(*at).unwrap_or_default()))
            }
            (RowQuestion::Choice(asked), Answer::Number(at)) => {
                Ok(asked.chosen(usize::try_from(*at).unwrap_or_default()))
            }
            (_, Answer::Text(text)) => self.answer(text),
            _ => Ok(RowEdit::default()),
        }
    }
}

/// A picker under a title, a row each choice as shown, answered by the choice's place, opening on the current one.
pub(crate) fn choice_prompt(title: &str, shown: Vec<String>, current: usize) -> Dialog {
    let rows = (0..)
        .zip(shown)
        .map(|(at, shown)| ChoiceRow { cells: vec![shown], answer: Answer::Number(at) });
    Dialog::choice(title, rows.collect()).with_cursor(current)
}

impl RowEdit {
    /// An edit writing one row of the step.
    pub fn write(row: &str, value: Option<Data>) -> RowEdit {
        RowEdit { rows: StepRows::write(row, value), ..RowEdit::default() }
    }

    pub(super) fn question(question: RowQuestion) -> RowEdit {
        RowEdit { question: Some(question), ..RowEdit::default() }
    }

    fn clear_step_sound() -> RowEdit {
        let rows = StepRows { clear_sound: true, ..StepRows::default() };
        RowEdit { rows, ..RowEdit::default() }
    }
}

impl RowKind {
    /// The kind of a row by its word: a keyswitch's slot, else the kind its row declares, else a statement's part, a
    /// toggle where it is kept as one, a cycle where it has choices, and else a number.
    pub fn of(name: &str) -> RowKind {
        if slot_of_row(name).is_some() {
            return RowKind::KeyswitchSlot;
        }
        let row = described(name);
        match row.edit_kind {
            Some(kind) => kind,
            None if PatternRows::statement_place(name).is_some() => RowKind::Statement,
            None if row.is_toggle() => RowKind::Toggle,
            None if !row.choices.is_empty() => RowKind::cycle_of(name),
            None => RowKind::Number,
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
impl PatternRows<'_> {
    /// Whether an act does anything on a step of a row: none on a cell that can hold no value there, drawn blocked; a
    /// drum's notes by letter and Degree's digits and steps on a melodic pattern, clearing a step that has a note.
    pub fn offers(&self, act: RowAct, place: RowCell<'_>) -> bool {
        if self.blocked(place.row, place.step) {
            return false;
        }
        let is_drum = self.is_drum();
        match (RowKind::of(place.row), act) {
            (RowKind::Degree, RowAct::Note) => is_drum,
            (RowKind::Degree, RowAct::PlaceNote) => is_drum && !self.is_note(place.step),
            (
                RowKind::Degree,
                RowAct::Digit | RowAct::Less | RowAct::More | RowAct::ToggleNote | RowAct::Ask,
            ) => !is_drum,
            (RowKind::Degree, RowAct::Clear) => self.is_note(place.step),
            (
                RowKind::Octave,
                RowAct::Digit | RowAct::Less | RowAct::More | RowAct::Ask | RowAct::Clear,
            )
            | (
                RowKind::Cycle | RowKind::NumberedCycle,
                RowAct::Less | RowAct::More | RowAct::Choose | RowAct::Clear,
            )
            | (RowKind::NumberedCycle, RowAct::Digit)
            | (RowKind::Toggle | RowKind::KeyswitchSlot, RowAct::Toggle | RowAct::Clear)
            | (
                RowKind::Chord(_) | RowKind::Statement,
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
            (RowKind::Degree, RowAct::Ask) => self.degree_prompt(step),
            (RowKind::Degree, RowAct::Clear) => RowEdit::clear_step_sound(),
            (RowKind::Octave, RowAct::Digit) => self.type_octave(press),
            (RowKind::Octave, RowAct::Ask) => self.octave_prompt(step),
            (RowKind::Cycle | RowKind::NumberedCycle, RowAct::Choose) => self.choice_prompt(place),
            (RowKind::NumberedCycle, RowAct::Digit) => type_choice(row, press),
            (RowKind::Number, RowAct::Digit) => type_number(row, press),
            (RowKind::Toggle, RowAct::Toggle) => self.toggle(row, step),
            (RowKind::Toggle, RowAct::Clear) => RowEdit::write(row, Some(Data::Bool(false))),
            (RowKind::KeyswitchSlot, RowAct::Toggle) => self.toggle_slot(place),
            (RowKind::KeyswitchSlot, RowAct::Clear) => self.turn_slot_off(place),
            (RowKind::Chord(opens_on), RowAct::Choose) => {
                RowEdit::question(RowQuestion::Chord { opens_on })
            }
            (RowKind::Statement, RowAct::Choose) => self.statement_prompt(place),
            (RowKind::Statement, RowAct::Clear) => self.statement_part(row, step, None),
            (RowKind::Gate, RowAct::Ask) => self.gate_prompt(place),
            (RowKind::Number, RowAct::Ask) => self.number_prompt(place),
            (_, RowAct::Clear) => RowEdit::write(row, None),
            _ => RowEdit::default(),
        }
    }

    fn set_slot(&self, slot: usize, step: usize, state: SlotState) -> RowEdit {
        let mut slots: Vec<usize> = value(self.pattern(), PatternRowWords::KEYSWITCH, step)
            .and_then(Data::as_list)
            .map_or(Vec::new(), |held| {
                held.iter().filter_map(|each| usize::try_from(each.as_whole()?).ok()).collect()
            });
        slots.retain(|each| *each != slot);
        if state == SlotState::On {
            slots.push(slot);
        }
        RowEdit { rows: StepRows::from_slots(slots), ..RowEdit::default() }
    }

    fn drum_note(&self, step: usize, key: &str) -> RowEdit {
        let note = Data::text(&key.to_uppercase());
        self.with_note(step, RowEdit::write(PatternRowWords::DEGREE, Some(note)))
    }

    fn type_degree(&self, step: usize, press: &RowInput<'_>) -> RowEdit {
        let limit = self.degree_limit() as i64;
        let digits = typed_number(press.typed, &press.typed_character(), MIN_DEGREE, limit);
        write_typed(digits, |number| self.put_degree(step, number))
    }

    /// A step's note put at a degree of the Degree gauge, held to the degrees the step may take, as its digit typed
    /// puts it; none on a row other than a melodic pattern's Degree, or a step that cannot hold a note.
    pub fn gauge_degree(&self, place: RowCell<'_>, degree: i64) -> Option<RowEdit> {
        let is_degree = RowKind::of(place.row) == RowKind::Degree;
        let limit = self.degree_limit() as i64;
        (is_degree && self.offers(RowAct::Digit, place))
            .then(|| self.put_degree(place.step, degree.clamp(MIN_DEGREE, limit)))
    }

    /// A step's note put at a degree, its default octave with it.
    fn put_degree(&self, step: usize, degree: i64) -> RowEdit {
        self.with_note(step, RowEdit::write(PatternRowWords::DEGREE, Some(Data::whole(degree))))
    }

    fn toggle_note(&self, step: usize) -> RowEdit {
        if self.is_note(step) {
            return RowEdit::clear_step_sound();
        }
        self.put_degree(step, MIN_DEGREE)
    }

    /// The octaves a step may be put in, lowest and highest, as the pattern stores them.
    pub fn octave_range() -> (i64, i64) {
        let described = described(PatternRowWords::OCTAVE);
        (described.lowest.unwrap_or(0), described.highest.unwrap_or(MAX_OCTAVE))
    }

    fn type_octave(&self, press: &RowInput<'_>) -> RowEdit {
        let (lowest, highest) = Self::octave_range();
        let shown = |octave| shown_octave(self.setlist(), octave);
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
        let state = if self.slot_is_on(slot, place.step) { SlotState::Off } else { SlotState::On };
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
        let shown = value(self.pattern(), place.row, place.step)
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
        let now = value(self.pattern(), row, place.step)
            .and_then(Data::as_whole)
            .map_or(self.blank_number(row), |whole| whole as i64);
        RowEdit::question(RowQuestion::Number(number_question(row, number_range(row), now)))
    }

    /// The Degree asked in a box, from the first up to the scale's limit, as its digits type it; the step's note
    /// written with it, as a typed Degree writes it.
    fn degree_prompt(&self, step: usize) -> RowEdit {
        let row = PatternRowWords::DEGREE;
        let range = (MIN_DEGREE, self.degree_limit() as i64);
        let now = value(self.pattern(), row, step).and_then(Data::as_i64).unwrap_or(MIN_DEGREE);
        let alongside = self.with_note(step, RowEdit::default()).rows.writes;
        let asked = NumberQuestion { alongside, ..number_question(row, range, now) };
        RowEdit::question(RowQuestion::Number(asked))
    }

    /// The Octave asked in a box, numbered by the set's labels as its digits type it.
    fn octave_prompt(&self, step: usize) -> RowEdit {
        let row = PatternRowWords::OCTAVE;
        let (lowest, highest) = Self::octave_range();
        let shown = |octave| shown_octave(self.setlist(), octave);
        let now = value(self.pattern(), row, step)
            .and_then(Data::as_i64)
            .unwrap_or(self.default_octave());
        let asked = number_question(row, (shown(lowest), shown(highest)), shown(now));
        let shown_offset = shown(0);
        RowEdit::question(RowQuestion::Number(NumberQuestion { shown_offset, ..asked }))
    }

    /// A row's choices asked in a picker titled as the row, each as its cell shows it, opening on the step's value.
    fn choice_prompt(&self, place: RowCell<'_>) -> RowEdit {
        let choices = row_choices(place.row);
        let held = value(self.pattern(), place.row, place.step);
        let shown = choices
            .iter()
            .map(|choice| PatternRows::value_shown(place.row, stored_choice(choice).as_ref()))
            .collect();
        RowEdit::question(RowQuestion::Choice(ChoiceQuestion {
            row: place.row.to_string(),
            title: row_label(place.row).to_string(),
            current: choice_place(&choices, held),
            choices,
            shown,
        }))
    }

    /// Adds the default octave, and removes a tie, because a step with a note cannot be tied.
    fn with_note(&self, step: usize, mut edit: RowEdit) -> RowEdit {
        if value(self.pattern(), PatternRowWords::TIE, step).is_some_and(|tie| tie.is_true()) {
            edit.rows.writes.push((PatternRowWords::TIE.to_string(), Some(Data::Bool(false))));
        }
        if value(self.pattern(), PatternRowWords::OCTAVE, step).is_none() {
            edit.rows.writes.push((
                PatternRowWords::OCTAVE.to_string(),
                Some(Data::whole(self.default_octave())),
            ));
        }
        edit
    }

    fn toggle(&self, row: &str, step: usize) -> RowEdit {
        let on = value(self.pattern(), row, step).is_some_and(|value| value.is_true());
        let mut edit = RowEdit::default();
        if described(row).needs_note && !on && !self.is_note(step) {
            let note =
                if self.is_drum() { Data::text(DRUM_GRAB_NOTE) } else { Data::whole(MIN_DEGREE) };
            edit = self.with_note(step, RowEdit::write(PatternRowWords::DEGREE, Some(note)));
        }
        edit.rows.writes.push((row.to_string(), Some(Data::Bool(!on))));
        edit
    }

    /// `[` or `]` on a row: its value stepped down or up, as its kind steps it.
    fn nudge(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let held = value(self.pattern(), row, step);
        let whole = held.and_then(Data::as_whole).map(|whole| whole as i64);
        match RowKind::of(row) {
            RowKind::Degree => self.nudge_degree(step, offset),
            RowKind::Octave => {
                let (lowest, highest) = Self::octave_range();
                let now = whole.unwrap_or(self.default_octave());
                RowEdit::write(row, Some(Data::whole((now + offset).clamp(lowest, highest))))
            }
            RowKind::Gate => RowEdit::write(row, Some(Data::text(&self.next_gate(held, offset)))),
            RowKind::Statement => self.nudge_statement(row, step, offset),
            RowKind::Chord(list) => nudge_chord(row, list, held, offset),
            RowKind::Cycle | RowKind::NumberedCycle => {
                let choices = row_choices(row);
                let place = choice_place(&choices, held) as i64;
                let moved = (place + offset).rem_euclid(choices.len() as i64) as usize;
                RowEdit::write(row, stored_choice(&choices[moved]))
            }
            RowKind::Toggle | RowKind::KeyswitchSlot | RowKind::Number => {
                let (lowest, highest) = number_range(row);
                let now = whole.unwrap_or(self.blank_number(row));
                RowEdit::write(row, Some(Data::whole((now + offset).clamp(lowest, highest))))
            }
        }
    }

    fn nudge_degree(&self, step: usize, offset: i64) -> RowEdit {
        let Some(size) = self.scale_size() else {
            let now = value(self.pattern(), PatternRowWords::DEGREE, step)
                .and_then(Data::as_i64)
                .unwrap_or(0);
            let moved = (now + offset).clamp(MIN_DEGREE, self.degree_limit() as i64);
            return self.put_degree(step, moved);
        };
        let size = size as i64;
        let mut edit = RowEdit::default();
        let degree = match self.shown_degree(step) {
            None => MIN_DEGREE,
            Some(current) => {
                let degree = current + offset;
                let scale = self.scale().unwrap_or_default().to_string();
                if degree > size {
                    edit.refusal = Some(Refused::said(named(
                        errors::ERR_TOP_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    )));
                    size
                } else if degree < MIN_DEGREE {
                    edit.refusal = Some(Refused::said(named(
                        errors::ERR_BOTTOM_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    )));
                    MIN_DEGREE
                } else {
                    degree
                }
            }
        };
        let shift = self.octave_shift(step);
        if shift != 0 {
            let now = value(self.pattern(), PatternRowWords::OCTAVE, step)
                .and_then(Data::as_whole)
                .map_or(self.default_octave(), |whole| whole as i64);
            let octave = Some(Data::whole(now + shift));
            edit.rows.writes.push((PatternRowWords::OCTAVE.to_string(), octave));
        }
        edit.rows.writes.push((PatternRowWords::DEGREE.to_string(), Some(Data::whole(degree))));
        // The octave above must not be replaced with the default one.
        let mut filled = self.with_note(step, RowEdit::default());
        filled.rows.writes.retain(|(row, _)| !(row == PatternRowWords::OCTAVE && shift != 0));
        edit.rows.writes.extend(filled.rows.writes);
        edit
    }

    fn next_gate(&self, held: Option<&Data>, offset: i64) -> String {
        let step = self.setlist().pattern_step_size(self.pattern());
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

fn type_number(row: &str, press: &RowInput<'_>) -> RowEdit {
    let (lowest, highest) = number_range(row);
    let digits = typed_number(press.typed, &press.typed_character(), lowest, highest);
    write_typed(digits, |number| RowEdit::write(row, Some(Data::whole(number))))
}

impl RowKind {
    /// The kind of a row of choices: a numbered cycle where every choice is a number, so that a digit typed chooses
    /// one; else a cycle.
    fn cycle_of(row: &str) -> RowKind {
        let choices = described(row).choices;
        let is_numbered =
            !choices.is_empty() && choices.iter().all(|choice| matches!(choice, Plain::Whole(_)));
        if is_numbered {
            RowKind::NumberedCycle
        } else {
            RowKind::Cycle
        }
    }
}

/// A row of numbered choices given the choice its digits type, from 0, which chooses the blank as an inversion of 0
/// is none, to its highest choice.
fn type_choice(row: &str, press: &RowInput<'_>) -> RowEdit {
    let choices = described(row).choices;
    let highest = choices.iter().filter_map(|choice| plain_data(choice).as_i64()).max();
    let digits = typed_number(press.typed, &press.typed_character(), 0, highest.unwrap_or(0));
    write_typed(digits, |number| {
        let chosen = choices.contains(&Plain::Whole(number)).then(|| Data::whole(number));
        RowEdit::write(row, chosen)
    })
}

/// A number a row asks in a box titled with its label and bounds, stored as typed, nothing written beside it.
fn number_question(row: &str, (lowest, highest): (i64, i64), value: i64) -> NumberQuestion {
    let label = row_label(row).to_string();
    let title = named(
        messages::MSG_NUMBER_PROMPT,
        &[
            (fill::ROW, label.as_str().into()),
            (fill::LOW, lowest.into()),
            (fill::HIGH, highest.into()),
        ],
    );
    NumberQuestion {
        row: row.to_string(),
        title,
        value,
        lowest,
        highest,
        shown_offset: 0,
        alongside: Vec::new(),
    }
}

/// The values a row of choices steps through, its blank first, as the step stores them.
fn row_choices(row: &str) -> Vec<Data> {
    let described = described(row);
    std::iter::once(&described.blank).chain(described.choices).map(plain_data).collect()
}

/// The place among a row's choices of the value a step holds, a step holding none at the blank.
fn choice_place(choices: &[Data], held: Option<&Data>) -> usize {
    let now = held.or(choices.first());
    choices.iter().position(|choice| Some(choice) == now).unwrap_or(0)
}

/// A choice as the step stores it: none for a blank that is no value.
fn stored_choice(choice: &Data) -> Option<Data> {
    (!choice.is_null()).then(|| choice.clone())
}

fn number_range(row: &str) -> (i64, i64) {
    let described = described(row);
    (described.lowest.unwrap_or(0), described.highest.unwrap_or(MAX_MIDI_NUMBER))
}

/// A chord's row stepped to its next or last option, stopping at either end.
fn nudge_chord(row: &str, list: ChordList, held: Option<&Data>, offset: i64) -> RowEdit {
    let options = chord_options(row, list);
    let shown = held.map(data_text);
    let place =
        options.iter().position(|option| option.as_ref().map(data_text) == shown).unwrap_or(0);
    let moved = (place as i64 + offset).clamp(0, options.len() as i64 - 1) as usize;
    RowEdit::write(row, options[moved].clone())
}

/// The options a chord's row steps through, none first: the qualities, a single tension each, or the scale types.
fn chord_options(row: &str, list: ChordList) -> Vec<Option<Data>> {
    let mut options = vec![None];
    match list {
        ChordList::Quality => options.extend(CHORD_SYMBOLS.iter().map(|symbol| {
            Some(symbol.parse::<i128>().map_or_else(|_| Data::text(symbol), Data::Whole))
        })),
        ChordList::Tension => options.extend(
            described(row)
                .choices
                .iter()
                .map(|tension| Some(Data::List(vec![plain_data(tension)]))),
        ),
        ChordList::Scale => {
            options.extend(SCALE_TYPES_IN_ORDER.iter().map(|kind| Some(Data::text(kind))));
        }
        ChordList::Inversion | ChordList::Double => {}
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
