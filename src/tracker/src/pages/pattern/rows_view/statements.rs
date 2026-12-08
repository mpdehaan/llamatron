// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Steps, asks for and writes the parts of a step's statements.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_STATEMENT_NUMBER;
use llamatron_model::schema::tables::pattern_rows::row_label;
use llamatron_names::file_format::{
    DIVIDING_OPERATORS, DRAW_NAMES, OPERATORS, RESULT_COMPARISONS, VALUE_NAMES,
};
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, marks, messages, named};

use super::edits::{RowEdit, RowQuestion};
use super::keys::RowCell;
use super::{data_text, Rows};
use crate::pages::pattern::statements::{new_statement, with_operator, with_part};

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

#[derive(Clone)]
pub struct StatementChange {
    kind: &'static str,
    part: &'static str,
    statement: Option<Data>,
}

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
            .map(|choice| {
                choice
                    .as_ref()
                    .map_or(marks::MSG_NONE_SHOWN.to_string(), data_text)
            })
            .collect()
    }

    pub fn current_place(&self) -> usize {
        let choices = self.choices.as_deref().unwrap_or_default();
        choices
            .iter()
            .position(|choice| *choice == self.current)
            .unwrap_or(0)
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
            (file_format::StatementPart::OPERATOR, Some(statement), Some(operator)) => Some(
                with_operator(&statement, operator.as_str().unwrap_or_default()),
            ),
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
                        refusal: Some(errors::ERR_CANNOT_DIVIDE_BY_ZERO.to_string()),
                        ..RowEdit::default()
                    };
                }
                Some(with_part(&statement, part, value))
            }
        };
        RowEdit {
            statement: Some((kind, stored)),
            ..RowEdit::default()
        }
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

impl<'a> Rows<'a> {
    pub(super) fn nudge_statement(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let Some((kind, place)) = Self::statement_place(row) else {
            return RowEdit::default();
        };
        let statement = self.whole_statement(kind, step);
        let part = STATEMENT_PART_NAMES[place];
        let current = statement
            .as_ref()
            .and_then(|statement| statement.get(part))
            .cloned();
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
        let parts = self.statement(kind, step)?;
        let pairs = parts
            .iter()
            .zip(STATEMENT_PART_NAMES)
            .filter_map(|(value, part)| value.map(|value| (Data::text(part), value.clone())))
            .collect();
        Some(Data::Map(pairs))
    }

    pub(super) fn statement_part(&self, row: &str, step: usize, chosen: Option<Data>) -> RowEdit {
        let Some((kind, place)) = Self::statement_place(row) else {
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
        let Some((kind, spot)) = Self::statement_place(place.row) else {
            return RowEdit::default();
        };
        let part = STATEMENT_PART_NAMES[spot];
        let statement = self.whole_statement(kind, place.step);
        if statement.is_none() && part != file_format::StatementPart::REGISTER {
            return RowEdit::default();
        }
        let current = statement
            .as_ref()
            .and_then(|statement| statement.get(part))
            .cloned();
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
            change: StatementChange {
                kind,
                part,
                statement,
            },
            choices,
            current,
        }))
    }
}
