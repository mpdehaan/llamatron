// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command substitutions of a line, `$(...)` or in backquotes, found where the shell finds them: outside quotes
//! and inside double quotes, never inside single quotes or after a backslash.

use crate::constants::shell_command::{
    BACKQUOTE, DOUBLE_QUOTE, ESCAPE, GROUP_END, GROUP_START, SINGLE_QUOTE, SUBSTITUTED, VARIABLE,
};

/// A line with a mark in the place of each command substitution, and the line that each one runs, in order.
#[derive(Default)]
pub(super) struct SplitLine {
    pub(super) line: String,
    pub(super) substitutions: Vec<String>,
}

/// A line split from its command substitutions; one inside another stays in the line of the outer one.
pub(super) fn split_substitutions(line: &str) -> SplitLine {
    let mut reader = SubstitutionReader::default();
    for character in line.chars() {
        reader.read(character);
    }
    reader.split
}

/// A line as it is read: what is open, each by the character that ends it; how many were open where the substitution
/// being read starts; and whether the character before was a backslash that escapes, or the `$` of a substitution.
#[derive(Default)]
struct SubstitutionReader {
    split: SplitLine,
    open: Vec<char>,
    substitution_at: Option<usize>,
    is_escaped: bool,
    is_after_variable: bool,
}

impl SubstitutionReader {
    /// Read the next character.
    fn read(&mut self, character: char) {
        let is_escaped = std::mem::take(&mut self.is_escaped);
        let is_after_variable = std::mem::take(&mut self.is_after_variable);
        if is_escaped {
            self.write(character);
            return;
        }
        let inside = self.open.last().copied();
        self.is_escaped = character == ESCAPE && inside != Some(SINGLE_QUOTE);
        self.is_after_variable = character == VARIABLE && inside != Some(SINGLE_QUOTE);
        if inside == Some(character) {
            self.close(character);
        } else if let Some(end) = end_of(character, inside, is_after_variable) {
            let substitutes =
                character == BACKQUOTE || (character == GROUP_START && is_after_variable);
            self.open(character, end, substitutes);
        } else {
            self.write(character);
        }
    }

    /// Open a quote, a group or a substitution, a substitution outside every other one leaving its mark in the line.
    fn open(&mut self, character: char, end: char, substitutes: bool) {
        if substitutes && self.substitution_at.is_none() {
            self.substitution_at = Some(self.open.len());
            self.split.line.push(SUBSTITUTED);
            self.split.substitutions.push(String::new());
        } else {
            self.write(character);
        }
        self.open.push(end);
    }

    /// Close what was opened last, the substitution being read where it is that.
    fn close(&mut self, character: char) {
        self.open.pop();
        if self.substitution_at == Some(self.open.len()) {
            self.substitution_at = None;
        } else {
            self.write(character);
        }
    }

    /// Write a character to the line of the substitution being read, or to the line outside them.
    fn write(&mut self, character: char) {
        match self.split.substitutions.last_mut() {
            Some(substitution) if self.substitution_at.is_some() => substitution.push(character),
            _ => self.split.line.push(character),
        }
    }
}

/// The character that ends what a character opens where it is; None where it opens nothing: in single quotes nothing
/// opens, and in double quotes only a substitution does.
fn end_of(character: char, inside: Option<char>, is_after_variable: bool) -> Option<char> {
    let is_text = match inside {
        Some(SINGLE_QUOTE) => true,
        Some(DOUBLE_QUOTE) => {
            character != BACKQUOTE && !(character == GROUP_START && is_after_variable)
        }
        _ => false,
    };
    match character {
        _ if is_text => None,
        SINGLE_QUOTE | DOUBLE_QUOTE | BACKQUOTE => Some(character),
        GROUP_START => Some(GROUP_END),
        _ => None,
    }
}
