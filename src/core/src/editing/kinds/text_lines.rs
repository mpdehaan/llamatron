// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Lines of text, such as a pattern's words: a list of texts in the file, `false` for none, typed as one text of lines,
//! each line one place of the list.

use llamatron_strings::errors;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::kind_error;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::setting::Wording;
use crate::editing::value_error::{NearestValueError, ValueError};

/// What stands between two lines when they are typed as one text.
const LINE_BREAK: &str = "\n";
/// What the file writes for a text cleared to no lines, which tells it from one left out.
const NO_LINES: Data = Data::Bool(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextLinesKind;

impl TextLinesKind {
    /// The lines of a typed text: none for no text, and a line ending the text starts no line after it.
    fn lines_of(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }
}

impl TakesEveryValue for TextLinesKind {}

impl ValueKind for TextLinesKind {
    type Value = Vec<String>;
    type Default = &'static [&'static str];

    fn default_value(&self, default: &'static [&'static str]) -> Vec<String> {
        default.iter().map(|line| line.to_string()).collect()
    }

    fn kind_default(&self) -> Vec<String> {
        Vec::new()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<Vec<String>, NearestValueError> {
        if *data == NO_LINES {
            return Ok(Vec::new());
        }
        let line = |item: &Data| item.as_str().map(str::to_string);
        let lines = data.as_list().and_then(|items| items.iter().map(line).collect());
        lines.ok_or_else(|| kind_error(wording, errors::ERR_NOT_LINES_OF_TEXT, data, &[]))
    }

    fn written(&self, value: &Vec<String>) -> Data {
        if value.is_empty() {
            return NO_LINES;
        }
        Data::List(value.iter().map(|line| Data::text(line)).collect())
    }

    fn to_plain(&self, value: &Vec<String>) -> PlainValue {
        PlainValue::Text(value.join(LINE_BREAK))
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Vec<String>> {
        match plain {
            PlainValue::Text(text) => Some(Self::lines_of(text)),
            PlainValue::List(_) => Vec::<String>::from_plain(plain),
            _ => None,
        }
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }

    fn typed(&self, text: &str) -> Result<Vec<String>, ValueError> {
        Ok(Self::lines_of(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "Words";
    const TYPED: &str = "Three\n\nGo\n";
    /// The lines of what is typed.
    const TYPED_LINES: [&str; 3] = ["Three", "", "Go"];

    /// The lines of what is typed, as the kind holds them.
    fn typed_lines() -> Vec<String> {
        TYPED_LINES.map(str::to_string).to_vec()
    }

    #[test]
    fn each_typed_line_is_one_line_a_blank_one_kept_and_a_last_line_break_starting_none() {
        let lines = TextLinesKind.typed(TYPED).expect("every text is taken");
        assert_eq!(lines, TYPED_LINES);
        assert_eq!(TextLinesKind.typed("").ok(), Some(Vec::new()), "no text is no lines");
    }

    #[test]
    fn lines_read_back_as_written_and_anything_but_a_list_of_texts_is_refused() {
        let wording = Wording { name: NAME, text: None };
        let lines = typed_lines();
        let written = TextLinesKind.written(&lines);
        assert_eq!(TextLinesKind.taken(&wording, &written).ok(), Some(lines));
        assert_eq!(TextLinesKind.written(&Vec::new()), Data::Bool(false), "no lines");
        assert_eq!(TextLinesKind.taken(&wording, &Data::Bool(false)).ok(), Some(Vec::new()));
        assert!(TextLinesKind.taken(&wording, &Data::text(NAME)).is_err(), "one text");
        assert!(TextLinesKind.taken(&wording, &Data::List(vec![Data::whole(1)])).is_err());
    }

    #[test]
    fn lines_are_shown_as_one_text_that_types_back_to_them() {
        let lines = typed_lines();
        let shown = TextLinesKind.to_plain(&lines);
        assert_eq!(TextLinesKind.value_of(&shown), Some(lines));
    }
}
