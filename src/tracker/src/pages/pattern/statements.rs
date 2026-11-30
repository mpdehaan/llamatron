// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The statements about the draws that the pattern editor's When rows hold: how wide
//! each part is drawn, so that nothing moves as a line changes, and how a statement is started and changed part by part.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{
    Operator, ARITHMETIC_OPERATORS, DIVIDING_OPERATORS, OPERATORS, PARITY_OPERATORS,
    RESULT_COMPARISONS, VALUE_NAMES,
};
use llamatron_model::schema::tables::limits::MAX_STATEMENT_NUMBER;
use llamatron_names::file_format;
use llamatron_strings::labels;

use crate::ui::text::cell_width;

/// The parts of a statement: its register, its operator, a value, a comparison and what is compared with.
pub const STATEMENT_PARTS: usize = 5;

/// The widths of a statement's parts: its register, its operator, a value, a comparison and what is compared with.
pub fn part_widths() -> [usize; STATEMENT_PARTS] {
    let register = cell_width(labels::MSG_STATEMENT_IGNORED);
    let operator = OPERATORS
        .iter()
        .map(|each| cell_width(each))
        .max()
        .unwrap_or(0);
    let number = cell_width(&format!("{}", -MAX_STATEMENT_NUMBER));
    let value = VALUE_NAMES
        .iter()
        .map(|each| cell_width(each))
        .max()
        .unwrap_or(0)
        .max(number);
    let comparison = RESULT_COMPARISONS
        .iter()
        .map(|each| cell_width(each))
        .max()
        .unwrap_or(0);
    [register, operator, value, comparison, value]
}

/// The parts a statement holds after its operator, in order: none for odd and even, a value for a comparison, and a value,
/// a comparison and what to compare with for a sum.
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

// The parts of a statement, as the file names them.
/// What a new statement compares with, and what a dividing one divides by.
const NEW_NUMBER: i128 = 0;
const NEW_DIVISOR: i128 = 1;

/// The statement a line starts as once given a register: the register less than 0, which is then edited.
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

/// A statement with one part changed, the others kept in their order.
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

/// A statement given another operator, keeping each part the new operator still takes and filling in the rest, so that no
/// statement is left half written.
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
