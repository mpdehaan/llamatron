// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A value's text in two parts, its number and the unit after it, so that a page can line up numbers under numbers and
//! units under units.

use crate::template::{named, split_after, TemplateValue};

const CLOSING_BRACKET: char = ')';

/// A value's text: its number, such as "750" or "+3.5", with whatever its text writes before it; and what its text writes
/// after it, such as " ms" or "%", empty where it writes nothing. A value shown by a word, such as "off", is all number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValueText {
    pub number: String,
    pub unit: String,
}

impl ValueText {
    /// A value shown by a word or by a number with no unit.
    pub fn from_word(word: impl Into<String>) -> ValueText {
        ValueText { number: word.into(), unit: String::new() }
    }

    /// A template filled, its number the text up to the end of one of its fields and its unit the text after that. A
    /// number in brackets, such as "C1 (36)", has no unit.
    pub fn from_template(
        template: &str,
        number_field: &str,
        fields: &[(&str, TemplateValue)],
    ) -> ValueText {
        let (number, unit) = split_after(template, number_field);
        if unit.starts_with(CLOSING_BRACKET) {
            return ValueText::from_word(named(template, fields));
        }
        ValueText { number: named(number, fields), unit: named(unit, fields) }
    }

    /// The text in one piece, such as "750 ms".
    pub fn whole(&self) -> String {
        format!("{}{}", self.number, self.unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{fill, marks, synths};

    /// A time's unit is what follows its number, a sign belongs to its number, the text before a number belongs to it, and
    /// each in one piece is the template filled.
    #[test]
    fn a_filled_text_is_split_after_its_number() {
        const NUMBER: i64 = 12;
        let cases = [
            (synths::MSG_MILLISECONDS_SHOWN, fill::NUMBER, "", " ms"),
            (synths::MSG_SIGNED_PERCENT_SHOWN, fill::PERCENT, "+", "%"),
            (marks::MSG_PACE_SHOWN, fill::NUMBER, "every ", ""),
        ];
        for (template, field, before, unit) in cases {
            let fields = [(field, NUMBER.into())];
            let text = ValueText::from_template(template, field, &fields);
            assert_eq!(text.number, format!("{before}{NUMBER}"), "{template}");
            assert_eq!(text.unit, unit, "{template}");
            assert_eq!(text.whole(), named(template, &fields));
        }
    }
}
