// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a step's statements, each row one part of a statement: stepping a part, asking for one among its
//! choices or as a number, and writing the whole statement back.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{
    DIVIDING_OPERATORS, DRAW_NAMES, OPERATORS, RESULT_COMPARISONS, VALUE_NAMES,
};
use llamatron_model::schema::tables::limits::MAX_STATEMENT_NUMBER;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks, named};

use super::edits::{RowAsking, RowEdit};
use super::keys::RowPlace;
use super::{data_text, Rows};
use crate::settings::named_in;

/// The choices a statement's part steps through and its picker lists, in order: the draw it tests (none first), its
/// operator, or its comparison; None for a part that holds a number.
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

/// A step's statement of a kind and the part of it a row holds, before that part is given a value.
#[derive(Clone)]
pub struct StatementChange {
    kind: &'static str,
    part: &'static str,
    statement: Option<Data>,
}

/// What ENTER on a statement's row asks: the dialog's title, the change it makes, the part's choices (None where the
/// part holds a number), and the value it holds now.
pub struct StatementAsking {
    pub title: String,
    pub change: StatementChange,
    pub choices: Option<Vec<Option<Data>>>,
    pub current: Option<Data>,
}

impl StatementAsking {
    /// The choices as the picker shows them, an empty one as `(none)`.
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

    /// Where the value held now stands among the choices, the first where it is none of them.
    pub fn current_place(&self) -> usize {
        let choices = self.choices.as_deref().unwrap_or_default();
        choices
            .iter()
            .position(|choice| *choice == self.current)
            .unwrap_or(0)
    }

    /// The value held now, as the prompt shows it to be typed over.
    pub fn current_text(&self) -> String {
        self.current.as_ref().map(data_text).unwrap_or_default()
    }
}

impl StatementChange {
    /// The edit that gives the statement's part a value: a register starts a statement where there is none and no
    /// register takes it away, an operator keeps the parts it still takes, and nothing divides by zero.
    pub fn given(&self, chosen: Option<Data>) -> RowEdit {
        let (kind, part) = (self.kind, self.part);
        let stored = match (part, self.statement.clone(), chosen) {
            (file_format::StatementPart::REGISTER, _, None) => None,
            (file_format::StatementPart::REGISTER, None, Some(register)) => {
                Some(crate::pages::pattern::statements::new_statement(
                    register.as_str().unwrap_or_default(),
                ))
            }
            (_, None, _) => return RowEdit::default(),
            (file_format::StatementPart::OPERATOR, Some(statement), Some(operator)) => {
                Some(crate::pages::pattern::statements::with_operator(
                    &statement,
                    operator.as_str().unwrap_or_default(),
                ))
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
                        refusal: Some(
                            llamatron_strings::errors::ERR_CANNOT_DIVIDE_BY_ZERO.to_string(),
                        ),
                        ..RowEdit::default()
                    };
                }
                Some(crate::pages::pattern::statements::with_part(
                    &statement, part, value,
                ))
            }
        };
        RowEdit {
            statement: Some((kind, stored)),
            ..RowEdit::default()
        }
    }
}

/// The parts of a statement in the order its five rows hold them.
const STATEMENT_PART_NAMES: [&str; 5] = [
    file_format::StatementPart::REGISTER,
    file_format::StatementPart::OPERATOR,
    file_format::StatementPart::VALUE,
    file_format::StatementPart::COMPARISON,
    file_format::StatementPart::AGAINST,
];

impl<'a> Rows<'a> {
    /// Step a statement's part to its next or last choice, or its number up or down, stopping at each end.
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

    /// A step's statement of a kind as one mapping of its parts, or None where it names no register.
    fn whole_statement(&self, kind: &str, step: usize) -> Option<Data> {
        let parts = self.statement(kind, step)?;
        let pairs = parts
            .iter()
            .zip(STATEMENT_PART_NAMES)
            .filter_map(|(value, part)| value.map(|value| (Data::text(part), value.clone())))
            .collect();
        Some(Data::Map(pairs))
    }

    /// The edit that gives the cursor's step a row's part of its statement: a register starts a statement where there is
    /// none and no register takes it away, an operator keeps the parts it still takes, and nothing divides by zero.
    pub(super) fn statement_part(&self, row: &str, step: usize, chosen: Option<Data>) -> RowEdit {
        let Some((kind, place)) = Self::statement_place(row) else {
            return RowEdit::default();
        };
        let change = StatementChange {
            kind,
            part: STATEMENT_PART_NAMES[place],
            statement: self.whole_statement(kind, step),
        };
        change.given(chosen)
    }

    /// What ENTER on a statement's row asks: one of its part's choices in a picker, or its number in a prompt; nothing
    /// where the step has no statement yet and the part is not the one that starts it.
    pub(super) fn statement_asking(&self, place: RowPlace<'_>) -> RowEdit {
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
        let label = named_in(labels::MSG_ROW_LABELS, place.row);
        let choices = part_choices(part);
        let title = if choices.is_some() {
            label
        } else {
            named(
                llamatron_strings::messages::MSG_NUMBER_PROMPT,
                &[
                    (fill::ROW, label.as_str().into()),
                    (fill::LOW, (-MAX_STATEMENT_NUMBER).into()),
                    (fill::HIGH, MAX_STATEMENT_NUMBER.into()),
                ],
            )
        };
        RowEdit::asking(RowAsking::Statement(StatementAsking {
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
