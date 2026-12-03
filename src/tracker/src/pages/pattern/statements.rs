// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes a new statement, and changes a statement's parts.

use llamatron_model::file::data::Data;
use llamatron_names::file_format;
use llamatron_names::file_format::{
    Operator, ARITHMETIC_OPERATORS, DIVIDING_OPERATORS, PARITY_OPERATORS,
};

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

pub fn new_statement(register: &str) -> Data {
    Data::Map(vec![
        (
            Data::text(file_format::StatementPart::REGISTER),
            Data::text(register),
        ),
        (
            Data::text(file_format::StatementPart::OPERATOR),
            Data::text(Operator::LESS),
        ),
        (
            Data::text(file_format::StatementPart::VALUE),
            Data::Whole(NEW_NUMBER),
        ),
    ])
}

pub fn with_part(statement: &Data, part: &str, value: Data) -> Data {
    let mut pairs: Vec<(Data, Data)> = statement
        .as_map()
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    match pairs.iter_mut().find(|(key, _)| key.as_str() == Some(part)) {
        Some(pair) => pair.1 = value,
        None => pairs.push((Data::text(part), value)),
    }
    Data::Map(pairs)
}

/// Keeps the parts that the new operator takes, and fills in the rest.
pub fn with_operator(statement: &Data, operator: &str) -> Data {
    let divides = DIVIDING_OPERATORS.contains(&operator);
    let new_value = if divides { NEW_DIVISOR } else { NEW_NUMBER };
    let mut pairs = vec![
        (
            Data::text(file_format::StatementPart::REGISTER),
            statement
                .get(file_format::StatementPart::REGISTER)
                .cloned()
                .unwrap_or(Data::Null),
        ),
        (
            Data::text(file_format::StatementPart::OPERATOR),
            Data::text(operator),
        ),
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
