// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key on a row of a pattern's steps changes or asks, for every front end: the kind of each row, the acts each
//! kind offers and where, the edit each act makes of the cursor's step, which the model's write of a step makes, and
//! the dialog a question asks with the edit its answer makes.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::text_limit::TextLimit;
use llamatron_core::editing::typed::WholeRange;
use llamatron_math::Rational;
use llamatron_midi::MAX_MIDI_NUMBER;
use llamatron_strings::{fill, messages, named};

use super::{blank_number, described, PatternRows};
use crate::commands::dialog::{Answer, Check, ChoiceRow, Dialog};
use crate::file::constants::file_format::PatternRowWords;
use crate::objects::pattern::keyswitches::slot_of_row;
use crate::objects::pattern::notes::value;
use crate::objects::pattern::rows::{plain_data, row_label, Plain, RowKind};
use crate::objects::pattern::step_rows::StepRows;
use crate::pages::undo_grouping::UndoGrouping;

/// What a key does on a row: step its value down or up, clear it, flip it, type a digit, choose in the row's picker, or
/// ask its value in a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAct {
    Less,
    More,
    Clear,
    Toggle,
    Digit,
    Choose,
    Ask,
}

/// An act on a row, with the character of the key that made it, none for a key that types none or a click, and the
/// digits typed on the row before.
pub struct RowInput<'a> {
    pub act: RowAct,
    pub character: Option<char>,
    pub typed: &'a str,
}

impl RowInput<'_> {
    /// The digit the key types, as text; empty for a key that types none.
    fn typed_character(&self) -> String {
        self.character.map(String::from).unwrap_or_default()
    }
}

/// What an act does to the cursor's step: what is written to its rows, the undo step it belongs to, or a question asked
/// first.
#[derive(Default)]
pub struct RowEdit {
    pub rows: StepRows,
    pub grouping: UndoGrouping,
    pub question: Option<RowQuestion>,
}

/// What a row asks before it changes: a number in a range, or one of its choices in a picker.
#[derive(Clone, Debug, PartialEq)]
pub enum RowQuestion {
    Number(NumberQuestion),
    Choice(ChoiceQuestion),
}

/// A number a row asks: its title, and its value and bounds as the row shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberQuestion {
    pub row: String,
    pub title: String,
    pub value: i64,
    pub lowest: i64,
    pub highest: i64,
}

/// One of a row's choices asked in a picker: its title, the values in their order (a blank one first, as it is
/// stored), each as its cell shows it, and the place of the value the step has.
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

impl NumberQuestion {
    /// The edit a text typed in answer makes: the number written to its row, one past its bounds taking the nearer;
    /// refused where the text is no whole number.
    fn typed(&self, text: &str) -> Result<RowEdit, Refused> {
        let range = WholeRange { lowest: self.lowest, highest: self.highest };
        Ok(RowEdit::write(&self.row, Some(Data::whole(range.whole(text)?))))
    }
}

impl RowQuestion {
    /// The dialog the question asks: a number in a box that contains its value, or a row's choice in a picker.
    pub fn prompt(&self) -> Dialog {
        match self {
            RowQuestion::Number(asked) => {
                let check = Check::Text(TextLimit::ONE_LINE);
                Dialog::text_input(asked.title.clone(), asked.value.to_string(), check)
            }
            RowQuestion::Choice(asked) => {
                choice_prompt(&asked.title, asked.shown.clone(), asked.current)
            }
        }
    }

    /// The edit an answer to its prompt makes: the row's value chosen by its place, or the number typed; none where the
    /// answer is the one the prompt opened on, and refused where the text is no whole number.
    pub fn answered(&self, answer: &Answer) -> Result<RowEdit, Refused> {
        if self.prompt().is_opening_answer(answer) {
            return Ok(RowEdit::default());
        }
        match (self, answer) {
            (RowQuestion::Choice(asked), Answer::Number(at)) => {
                Ok(asked.chosen(usize::try_from(*at).unwrap_or_default()))
            }
            (RowQuestion::Number(asked), Answer::Text(text)) => asked.typed(text),
            _ => Ok(RowEdit::default()),
        }
    }
}

/// A picker under a title, a row each choice as shown, answered by the choice's place, opening on the current one.
pub(crate) fn choice_prompt(title: &str, shown: Vec<String>, current: usize) -> Dialog {
    let rows = (0..).zip(shown).map(|(at, shown)| ChoiceRow::new(vec![shown], Answer::Number(at)));
    Dialog::choice(title, rows.collect()).with_cursor(current)
}

impl RowEdit {
    /// An edit writing one row of the step.
    pub fn write(row: &str, value: Option<Data>) -> RowEdit {
        RowEdit { rows: StepRows::write(row, value), ..RowEdit::default() }
    }

    fn question(question: RowQuestion) -> RowEdit {
        RowEdit { question: Some(question), ..RowEdit::default() }
    }
}

impl RowKind {
    /// The kind of a row by its word: a keyswitch's slot, else the kind its row declares, else a toggle where it is
    /// stored as one, a cycle where it has choices, and else a number.
    pub fn of(name: &str) -> RowKind {
        if slot_of_row(name).is_some() {
            return RowKind::KeyswitchSlot;
        }
        let row = described(name);
        match row.edit_kind {
            Some(kind) => kind,
            None if row.is_toggle() => RowKind::Toggle,
            None if !row.choices.is_empty() => RowKind::cycle_of(name),
            None => RowKind::Number,
        }
    }

    /// The kind of a row of choices: a numbered cycle where every choice is a number, so that a digit typed chooses
    /// one; else a cycle.
    fn cycle_of(row: &str) -> RowKind {
        let choices = described(row).choices;
        if choices.iter().all(|choice| matches!(choice, Plain::Whole(_))) {
            RowKind::NumberedCycle
        } else {
            RowKind::Cycle
        }
    }

    /// Whether a row of the kind takes an act.
    fn takes(self, act: RowAct) -> bool {
        match act {
            RowAct::Clear => true,
            RowAct::Toggle => matches!(self, RowKind::Toggle | RowKind::KeyswitchSlot),
            RowAct::Less | RowAct::More => {
                matches!(self, RowKind::Cycle | RowKind::NumberedCycle | RowKind::Number)
            }
            RowAct::Choose => matches!(self, RowKind::Cycle | RowKind::NumberedCycle),
            RowAct::Digit => matches!(self, RowKind::NumberedCycle | RowKind::Number),
            RowAct::Ask => self == RowKind::Number,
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
    /// Whether an act does anything on a step of a row: none on a cell that can have no value there, drawn blocked.
    pub fn offers(&self, act: RowAct, place: RowCell<'_>) -> bool {
        !self.blocked(place.row, place.step) && RowKind::of(place.row).takes(act)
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
            (_, RowAct::Choose) => self.choice_prompt(place),
            (_, RowAct::Ask) => self.number_prompt(place),
            (RowKind::NumberedCycle, RowAct::Digit) => type_choice(row, press),
            (_, RowAct::Digit) => type_number(row, press),
            (RowKind::KeyswitchSlot, RowAct::Toggle) => self.toggle_slot(place),
            (_, RowAct::Toggle) => self.toggle(row, step),
            (RowKind::Toggle, RowAct::Clear) => RowEdit::write(row, Some(Data::Bool(false))),
            (RowKind::KeyswitchSlot, RowAct::Clear) => self.turn_slot_off(place),
            (_, RowAct::Clear) => RowEdit::write(row, self.cleared_value(row)),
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

    /// The number of a row's step, or the one a blank step plays at.
    fn number(&self, row: &str, step: usize) -> i64 {
        let whole = value(self.pattern(), row, step).and_then(Data::as_whole);
        whole.map_or(blank_number(row), |whole| whole as i64)
    }

    fn number_prompt(&self, place: RowCell<'_>) -> RowEdit {
        let range = number_range(place.row);
        RowEdit::question(RowQuestion::Number(NumberQuestion {
            row: place.row.to_string(),
            title: number_title(row_label(place.row), range),
            value: self.number(place.row, place.step),
            lowest: range.0,
            highest: range.1,
        }))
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

    fn toggle(&self, row: &str, step: usize) -> RowEdit {
        let on = value(self.pattern(), row, step).is_some_and(|value| value.is_true());
        RowEdit::write(row, Some(Data::Bool(!on)))
    }

    /// `[` or `]` on a row: its choice before or after, past either end round to the other, or its number one less or
    /// one more.
    fn nudge(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let moved = if RowKind::of(row) == RowKind::Number {
            let (lowest, highest) = number_range(row);
            Some(Data::whole((self.number(row, step) + offset).clamp(lowest, highest)))
        } else {
            let choices = row_choices(row);
            let place = choice_place(&choices, value(self.pattern(), row, step)) as i64;
            stored_choice(&choices[(place + offset).rem_euclid(choices.len() as i64) as usize])
        };
        RowEdit { grouping: UndoGrouping::Steps, ..RowEdit::write(row, moved) }
    }
}

fn type_number(row: &str, press: &RowInput<'_>) -> RowEdit {
    let (lowest, highest) = number_range(row);
    let digits = typed_number(press.typed, &press.typed_character(), lowest, highest);
    write_typed(digits, |number| RowEdit::write(row, Some(Data::whole(number))))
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

/// The title of the box a row's number is asked in: the row's label and the number's bounds.
pub(crate) fn number_title(label: &str, (lowest, highest): (i64, i64)) -> String {
    let words =
        [(fill::ROW, label.into()), (fill::LOW, lowest.into()), (fill::HIGH, highest.into())];
    named(messages::MSG_NUMBER_PROMPT, &words)
}

/// The values a row of choices steps through, its blank first, as the step stores them.
fn row_choices(row: &str) -> Vec<Data> {
    let described = described(row);
    std::iter::once(&described.blank).chain(described.choices).map(plain_data).collect()
}

/// The place among a row's choices of the value a step has, a step with none at the blank.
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

fn write_typed(digits: TypedNumber, write: impl FnOnce(i64) -> RowEdit) -> RowEdit {
    let Some(number) = digits.number else {
        return RowEdit { grouping: UndoGrouping::Digits(String::new()), ..RowEdit::default() };
    };
    RowEdit { grouping: UndoGrouping::Digits(digits.text), ..write(number) }
}

struct TypedNumber {
    number: Option<i64>,
    text: String,
}

fn typed_number(typed: &str, digit: &str, lowest: i64, highest: i64) -> TypedNumber {
    for text in [format!("{typed}{digit}"), digit.to_string()] {
        if let Ok(number) = Rational::parse_whole::<i64>(&text) {
            if (lowest..=highest).contains(&number) {
                return TypedNumber { number: Some(number), text };
            }
        }
    }
    TypedNumber { number: None, text: String::new() }
}
