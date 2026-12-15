// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a change to some lines of Rust only renames things: the lines before and after have the same shape, which
//! is their tokens with every name replaced by one mark. A change that only renames, or only moves a line break,
//! leaves a function as it was, so the check of touched functions passes over it (.claude/core/CODE.md, "The code").

use std::iter::Peekable;
use std::str::Chars;

use crate::rust_names::KEYWORDS;

/// What stands for any name in a shape.
pub(crate) const NAME_MARK: &str = "_";
/// The quote that opens and closes a text, and the mark that escapes a character in one.
const QUOTE: char = '"';
const ESCAPE: char = '\\';
/// The characters a name holds besides letters and digits, and the ones a number holds besides them.
const NAME_JOINER: char = '_';
const COMMENT_MARK: &str = "//";
const NUMBER_POINT: char = '.';
/// The comma and the braces, which the formatter adds and removes as it moves line breaks (a closure's or a match
/// arm's one expression is braced only where it does not fit its line), so a shape leaves them out.
const FORMATTER_MARKS: [char; 3] = [',', '{', '}'];
/// The rest of a text after its opening quote, with its quotes, as it is written.
fn read_text(characters: &mut Peekable<Chars<'_>>) -> String {
    let mut text = String::from(QUOTE);
    while let Some(character) = characters.next() {
        text.push(character);
        if character == ESCAPE {
            text.extend(characters.next());
        } else if character == QUOTE {
            break;
        }
    }
    text
}

/// The run of characters from here on that a test keeps.
fn read_while(characters: &mut Peekable<Chars<'_>>, keeps: fn(char) -> bool) -> String {
    let mut run = String::new();
    while let Some(character) = characters.next_if(|character| keeps(*character)) {
        run.push(character);
    }
    run
}

fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || character == NAME_JOINER
}

fn is_number_character(character: char) -> bool {
    is_name_character(character) || character == NUMBER_POINT
}

/// A word as a shape holds it: a keyword, which changes what the code does, as itself, any other name as the mark of a name.
fn word_token(word: String) -> String {
    if KEYWORDS.contains(&word.as_str()) {
        return word;
    }
    NAME_MARK.to_string()
}

/// The next token of a shape, or None where the characters are spent; spaces and the formatter's marks are passed over.
fn next_token(characters: &mut Peekable<Chars<'_>>) -> Option<String> {
    let skipped =
        |character: char| character.is_whitespace() || FORMATTER_MARKS.contains(&character);
    read_while(characters, skipped);
    let first = *characters.peek()?;
    if first == QUOTE {
        characters.next();
        return Some(read_text(characters));
    }
    if first.is_ascii_digit() {
        return Some(read_while(characters, is_number_character));
    }
    if is_name_character(first) {
        return Some(word_token(read_while(characters, is_name_character)));
    }
    characters.next();
    Some(first.to_string())
}

/// The shape of some lines of Rust: their tokens in order, every name replaced by one mark, with texts, numbers,
/// keywords and punctuation as they are written, and with spaces, line breaks, commas and braces left out.
fn shape(lines: &[String]) -> Vec<String> {
    let mut tokens = Vec::new();
    for line in lines {
        if line.trim_start().starts_with(COMMENT_MARK) {
            continue;
        }
        let mut characters = line.chars().peekable();
        while let Some(token) = next_token(&mut characters) {
            tokens.push(token);
        }
    }
    tokens
}

/// Whether a change leaves the code the same, apart from names, line breaks and comments.
pub fn is_rename_only(removed: &[String], added: &[String]) -> bool {
    shape(removed) == shape(added)
}
