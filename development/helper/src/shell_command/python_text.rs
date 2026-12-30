// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads a Python script's text into its names, texts and marks, its comments left out.

use super::character_reader::CharacterReader;
use crate::constants::python_text::{
    ESCAPED, FILLED_LETTER, LONG_TEXT_QUOTES, MOST_PREFIX_LETTERS, RAW_LETTER, TEXT_PREFIXES,
};
use crate::constants::shell_text::{LINE_END, UNREAD};

#[derive(Clone, PartialEq, Eq)]
pub(super) enum PythonToken {
    Name(String),
    /// A text, `UNREAD` in the place of what only the running script can work out.
    Text(String),
    Mark(char),
}

pub(super) struct PlacedToken {
    pub(super) token: PythonToken,
    pub(super) line: usize,
}

impl PlacedToken {
    pub(super) fn name(&self) -> Option<&str> {
        match &self.token {
            PythonToken::Name(name) => Some(name),
            PythonToken::Text(_) | PythonToken::Mark(_) => None,
        }
    }
}

pub(super) fn python_tokens(text: &str) -> Vec<PlacedToken> {
    let mut text = CharacterReader::new(text);
    let mut tokens = Vec::new();
    while let Some(character) = text.peek(0) {
        let line = text.line();
        let token = match character {
            '#' => {
                text.take_while(|character| character != LINE_END);
                None
            }
            _ if is_in_name(character) => Some(read_name(&mut text)),
            '\'' | '"' => Some(read_text(&mut text, "")),
            _ => {
                text.next();
                let is_mark = !character.is_whitespace() || character == LINE_END;
                is_mark.then_some(PythonToken::Mark(character))
            }
        };
        tokens.extend(token.map(|token| PlacedToken { token, line }));
    }
    tokens
}

/// Read a name, or a text that has letters before its quotes, such as `f"{name}"`.
fn read_name(text: &mut CharacterReader) -> PythonToken {
    let name = text.take_while(is_in_name);
    let is_prefix = name.len() <= MOST_PREFIX_LETTERS
        && name
            .chars()
            .all(|letter| TEXT_PREFIXES.contains(letter.to_ascii_lowercase()));
    if is_prefix && matches!(text.peek(0), Some('\'' | '"')) {
        return read_text(text, &name.to_ascii_lowercase());
    }
    PythonToken::Name(name)
}

fn read_text(text: &mut CharacterReader, prefix: &str) -> PythonToken {
    let quote = text.next().unwrap_or_default().to_string();
    let is_long = text.take(&quote.repeat(LONG_TEXT_QUOTES - 1));
    let end = quote.repeat(if is_long { LONG_TEXT_QUOTES } else { 1 });
    let mut value = String::new();
    while text.peek(0).is_some() && !text.take(&end) {
        let character = text.next().unwrap_or_default();
        match character {
            '\\' if prefix.contains(RAW_LETTER) => {
                value.push(character);
                value.extend(text.next());
            }
            '\\' => value.push(escaped(text.next())),
            '{' if prefix.contains(FILLED_LETTER) && !text.take("{") => {
                text.take_to('}');
                value.push(UNREAD);
            }
            _ => value.push(character),
        }
    }
    PythonToken::Text(value)
}

/// What a character after a backslash means.
fn escaped(character: Option<char>) -> char {
    let known = ESCAPED
        .into_iter()
        .find(|(letter, _)| Some(*letter) == character);
    known.map_or(UNREAD, |(_, meant)| meant)
}

fn is_in_name(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}
