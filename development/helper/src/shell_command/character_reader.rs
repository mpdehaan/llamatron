// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Goes through a text a character at a time, counting its lines, for the readers of the shell's language and Python's.

use crate::constants::shell_text::LINE_END;

pub(super) struct CharacterReader {
    characters: Vec<char>,
    at: usize,
    line: usize,
}

impl CharacterReader {
    pub(super) fn new(text: &str) -> Self {
        Self {
            characters: text.chars().collect(),
            at: 0,
            line: 1,
        }
    }

    pub(super) fn line(&self) -> usize {
        self.line
    }

    /// What is left to read.
    pub(super) fn rest(&self) -> &[char] {
        self.characters.get(self.at..).unwrap_or_default()
    }

    pub(super) fn peek(&self, ahead: usize) -> Option<char> {
        self.rest().get(ahead).copied()
    }

    pub(super) fn next(&mut self) -> Option<char> {
        let character = self.peek(0)?;
        self.at += 1;
        self.line += usize::from(character == LINE_END);
        Some(character)
    }

    pub(super) fn is_next(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(ahead, character)| self.peek(ahead) == Some(character))
    }

    pub(super) fn take(&mut self, text: &str) -> bool {
        let is_there = self.is_next(text);
        if is_there {
            self.take_count(text.chars().count());
        }
        is_there
    }

    pub(super) fn take_count(&mut self, count: usize) -> String {
        (0..count).filter_map(|_| self.next()).collect()
    }

    pub(super) fn take_while(&mut self, is_taken: impl Fn(char) -> bool) -> String {
        let taken = |next: &&char| is_taken(**next);
        let count = self.rest().iter().take_while(taken).count();
        self.take_count(count)
    }

    /// The text up to a character, which is taken too.
    pub(super) fn take_to(&mut self, end: char) -> String {
        let text = self.take_while(|character| character != end);
        self.next();
        text
    }
}
