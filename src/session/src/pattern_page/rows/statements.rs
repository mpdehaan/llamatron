// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step's statements on a pattern's steps, for every front end: a new statement, a part changed, stepped or asked.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{
    Operator, ARITHMETIC_OPERATORS, DIVIDING_OPERATORS, DRAW_NAMES, OPERATORS, PARITY_OPERATORS,
    RESULT_COMPARISONS, VALUE_NAMES,
};
use llamatron_model::objects::pattern::rows::{row_label, MAX_STATEMENT_NUMBER};
use llamatron_model::objects::pattern::step_rows::StepRows;
use llamatron_model::pages::pattern_rows::{data_text, PatternRows};
use llamatron_strings::text::marks;
use llamatron_strings::{errors, fill, messages};

use super::edits::{RowCell, RowEdit, RowKeys, RowQuestion};
use crate::prelude::*;

fn parts_of(operator: &str) -> &'static [&'static str] {
    if PARITY_OPERATORS.contains(&operator) {
        &[]
    } else if ARITHMETIC_OPERATORS.contains(&operator) {
        &[
            file_format::StatementPart::VALUE,
            file_format::StatementPart::COMPARISON,
            file_format::StatementPart::AGAINST,
        ]
    } else {
        &[file_format::StatementPart::VALUE]
    }
}

const NEW_NUMBER: i128 = 0;
const NEW_DIVISOR: i128 = 1;

fn new_statement(register: &str) -> Data {
    Data::Map(vec![
        (Data::text(file_format::StatementPart::REGISTER), Data::text(register)),
        (Data::text(file_format::StatementPart::OPERATOR), Data::text(Operator::LESS)),
        (Data::text(file_format::StatementPart::VALUE), Data::Whole(NEW_NUMBER)),
    ])
}

fn with_part(statement: &Data, part: &str, value: Data) -> Data {
    let mut pairs: Vec<(Data, Data)> =
        statement.as_map().map(<[(Data, Data)]>::to_vec).unwrap_or_default();
    match pairs.iter_mut().find(|(key, _)| key.as_str() == Some(part)) {
        Some(pair) => pair.1 = value,
        None => pairs.push((Data::text(part), value)),
    }
    Data::Map(pairs)
}

/// Keeps the parts that the new operator takes, and fills in the rest.
fn with_operator(statement: &Data, operator: &str) -> Data {
    let divides = DIVIDING_OPERATORS.contains(&operator);
    let new_value = if divides { NEW_DIVISOR } else { NEW_NUMBER };
    let mut pairs = vec![
        (
            Data::text(file_format::StatementPart::REGISTER),
            statement.get(file_format::StatementPart::REGISTER).cloned().unwrap_or(Data::Null),
        ),
        (Data::text(file_format::StatementPart::OPERATOR), Data::text(operator)),
    ];
    for part in parts_of(operator) {
        let starting = match *part {
            file_format::StatementPart::VALUE => Data::Whole(new_value),
            file_format::StatementPart::COMPARISON => Data::text(Operator::SAME),
            _ => Data::Whole(NEW_NUMBER),
        };
        let mut value = statement.get(part).cloned().unwrap_or(starting);
        if divides && *part == file_format::StatementPart::VALUE && value == Data::Whole(0) {
            value = Data::Whole(new_value);
        }
        pairs.push((Data::text(part), value));
    }
    Data::Map(pairs)
}

fn part_choices(part: &str) -> Option<Vec<Option<Data>>> {
    let texts = |names: &[&str]| -> Vec<Option<Data>> {
        names.iter().map(|name| Some(Data::text(name))).collect()
    };
    match part {
        file_format::StatementPart::REGISTER => {
            let mut choices = vec![None];
            choices.extend(texts(DRAW_NAMES));
            Some(choices)
        }
        file_format::StatementPart::OPERATOR => Some(texts(OPERATORS)),
        file_format::StatementPart::COMPARISON => Some(texts(RESULT_COMPARISONS)),
        _ => None,
    }
}

/// A part of a step's statement of a kind to change, and the statement as it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct StatementChange {
    kind: &'static str,
    part: &'static str,
    statement: Option<Data>,
}

/// What a statement's part asks: its title, the change an answer makes, its choices where it has them (else a number
/// is typed), and its value now.
#[derive(Clone, Debug, PartialEq)]
pub struct StatementQuestion {
    pub title: String,
    pub change: StatementChange,
    pub choices: Option<Vec<Option<Data>>>,
    pub current: Option<Data>,
}

impl StatementQuestion {
    pub fn shown_choices(&self) -> Vec<String> {
        let choices = self.choices.as_deref().unwrap_or_default();
        choices
            .iter()
            .map(|choice| choice.as_ref().map_or(marks::MSG_NONE_SHOWN.to_string(), data_text))
            .collect()
    }

    pub fn current_place(&self) -> usize {
        let choices = self.choices.as_deref().unwrap_or_default();
        choices.iter().position(|choice| *choice == self.current).unwrap_or(0)
    }

    /// The edit a number typed in answer makes; refused where it is no whole number or lies past the most a statement
    /// takes either way.
    pub fn typed(&self, text: &str) -> Result<RowEdit, Refused> {
        let range = WholeRange {
            lowest: -MAX_STATEMENT_NUMBER,
            highest: MAX_STATEMENT_NUMBER,
            refusal: errors::ERR_ROW_OUT_OF_RANGE,
        };
        let number = range.whole(text, &self.title)?;
        Ok(self.change.with_value(Some(Data::whole(number))))
    }

    /// The edit the choice of a row of its picker makes.
    pub fn chosen(&self, row: usize) -> RowEdit {
        let choices = self.choices.as_deref().unwrap_or_default();
        self.change.with_value(choices.get(row).cloned().flatten())
    }

    pub fn current_text(&self) -> String {
        self.current.as_ref().map(data_text).unwrap_or_default()
    }
}

impl StatementChange {
    pub fn with_value(&self, chosen: Option<Data>) -> RowEdit {
        let (kind, part) = (self.kind, self.part);
        let stored = match (part, self.statement.clone(), chosen) {
            (file_format::StatementPart::REGISTER, _, None) => None,
            (file_format::StatementPart::REGISTER, None, Some(register)) => {
                Some(new_statement(register.as_str().unwrap_or_default()))
            }
            (_, None, _) => return RowEdit::default(),
            (file_format::StatementPart::OPERATOR, Some(statement), Some(operator)) => {
                Some(with_operator(&statement, operator.as_str().unwrap_or_default()))
            }
            (_, Some(statement), None) => Some(statement),
            (part, Some(statement), Some(value)) => {
                let operator = statement
                    .get(file_format::StatementPart::OPERATOR)
                    .and_then(Data::as_str)
                    .unwrap_or_default();
                if part == file_format::StatementPart::VALUE
                    && DIVIDING_OPERATORS.contains(&operator)
                    && value == Data::Whole(0)
                {
                    return RowEdit {
                        refusal: Some(Refused::said(errors::ERR_CANNOT_DIVIDE_BY_ZERO.to_string())),
                        ..RowEdit::default()
                    };
                }
                Some(with_part(&statement, part, value))
            }
        };
        let rows = StepRows { statement: Some((kind, stored)), ..StepRows::default() };
        RowEdit { rows, ..RowEdit::default() }
    }
}

/// In the order of each kind's rows in STATEMENT_ROWS.
const STATEMENT_PART_NAMES: [&str; 5] = [
    file_format::StatementPart::REGISTER,
    file_format::StatementPart::OPERATOR,
    file_format::StatementPart::VALUE,
    file_format::StatementPart::COMPARISON,
    file_format::StatementPart::AGAINST,
];

impl<'a> RowKeys<'a> {
    pub(super) fn nudge_statement(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let Some((kind, place)) = PatternRows::statement_place(row) else {
            return RowEdit::default();
        };
        let statement = self.whole_statement(kind, step);
        let part = STATEMENT_PART_NAMES[place];
        let current = statement.as_ref().and_then(|statement| statement.get(part)).cloned();
        if let Some(choices) = part_choices(part) {
            let Some(at) = choices.iter().position(|choice| *choice == current) else {
                return RowEdit::default();
            };
            let moved = at as i64 + offset;
            if moved < 0 || moved >= choices.len() as i64 {
                return RowEdit::default();
            }
            return self.statement_part(row, step, choices[moved as usize].clone());
        }
        let number = match current.as_ref() {
            Some(Data::Text(name)) if VALUE_NAMES.contains(&name.as_str()) => 0,
            Some(value) => value.as_i64().unwrap_or(0) + offset,
            None => return RowEdit::default(),
        };
        if number.abs() > MAX_STATEMENT_NUMBER {
            return RowEdit::default();
        }
        self.statement_part(row, step, Some(Data::whole(number)))
    }

    fn whole_statement(&self, kind: &str, step: usize) -> Option<Data> {
        let parts = self.rows.statement(kind, step)?;
        let pairs = parts
            .iter()
            .zip(STATEMENT_PART_NAMES)
            .filter_map(|(value, part)| value.map(|value| (Data::text(part), value.clone())))
            .collect();
        Some(Data::Map(pairs))
    }

    pub(super) fn statement_part(&self, row: &str, step: usize, chosen: Option<Data>) -> RowEdit {
        let Some((kind, place)) = PatternRows::statement_place(row) else {
            return RowEdit::default();
        };
        let change = StatementChange {
            kind,
            part: STATEMENT_PART_NAMES[place],
            statement: self.whole_statement(kind, step),
        };
        change.with_value(chosen)
    }

    pub(super) fn statement_prompt(&self, place: RowCell<'_>) -> RowEdit {
        let Some((kind, spot)) = PatternRows::statement_place(place.row) else {
            return RowEdit::default();
        };
        let part = STATEMENT_PART_NAMES[spot];
        let statement = self.whole_statement(kind, place.step);
        if statement.is_none() && part != file_format::StatementPart::REGISTER {
            return RowEdit::default();
        }
        let current = statement.as_ref().and_then(|statement| statement.get(part)).cloned();
        let label = row_label(place.row).to_string();
        let choices = part_choices(part);
        let title = if choices.is_some() {
            label
        } else {
            named(
                messages::MSG_NUMBER_PROMPT,
                &[
                    (fill::ROW, label.as_str().into()),
                    (fill::LOW, (-MAX_STATEMENT_NUMBER).into()),
                    (fill::HIGH, MAX_STATEMENT_NUMBER.into()),
                ],
            )
        };
        RowEdit::question(RowQuestion::Statement(StatementQuestion {
            title,
            change: StatementChange { kind, part, statement },
            choices,
            current,
        }))
    }
}
