// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A piece of the program's code as the checks for repeated code measure, place and show it: its tokens counted, where
//! it starts and ends, and its text on one line.

use proc_macro2::{Delimiter, Group, LineColumn, Span, TokenStream, TokenTree};

/// The marks that break onto a line of their own in a long chain, and that end a list laid out one item a line.
const CHAIN_MARK: char = '.';
pub(crate) const LIST_MARK: char = ',';

/// How many tokens a stream holds, those inside its brackets included, a pair of brackets counting as one.
pub(crate) fn token_count(tokens: TokenStream) -> usize {
    tokens
        .into_iter()
        .map(|token| match token {
            TokenTree::Group(group) => 1 + token_count(group.stream()),
            _ => 1,
        })
        .sum()
}

/// Code on one line, spaced as its source is, without its comments: the same text however the code is laid out.
pub(crate) fn code_line(tokens: TokenStream) -> String {
    let mut line = String::new();
    let mut last_end = None::<LineColumn>;
    for token in tokens {
        let start = token.span().start();
        if last_end.is_some_and(|end| has_space(end, start, &token)) {
            line.push(' ');
        }
        last_end = Some(token.span().end());
        line.push_str(&token_text(&token));
    }
    line
}

/// Whether a token stands apart from the one before it: a space or a line break between them, but for the line break
/// before a chain's next call.
fn has_space(last_end: LineColumn, start: LineColumn, token: &TokenTree) -> bool {
    let is_dot = matches!(token, TokenTree::Punct(mark) if mark.as_char() == CHAIN_MARK);
    let is_next_call = is_dot && last_end.line != start.line;
    last_end != start && !is_next_call
}

/// One token's text, a bracket's with what it holds.
fn token_text(token: &TokenTree) -> String {
    let TokenTree::Group(group) = token else {
        return token.to_string();
    };
    let held = held_line(group);
    match group.delimiter() {
        Delimiter::Parenthesis => format!("({held})"),
        Delimiter::Bracket => format!("[{held}]"),
        Delimiter::Brace if held.is_empty() => "{}".to_string(),
        Delimiter::Brace => format!("{{ {held} }}"),
        Delimiter::None => held,
    }
}

/// What a bracket holds on one line, without the comma that ends a list laid out one item a line.
fn held_line(group: &Group) -> String {
    let line = code_line(group.stream());
    let last_line = group.stream().into_iter().last();
    let is_laid_out =
        last_line.is_some_and(|last| last.span().end().line != group.span_close().start().line);
    match line.strip_suffix(LIST_MARK) {
        Some(items) if is_laid_out => items.to_string(),
        _ => line,
    }
}

/// Where a piece of code stands: its file, its start and its end; and what a check names there.
pub(crate) struct CodePlace {
    pub(crate) path: String,
    start: LineColumn,
    end: LineColumn,
    pub(crate) name: String,
}

impl CodePlace {
    /// The place of the code from its first token to its last.
    pub(crate) fn new(path: &str, (first, last): (Span, Span), name: &str) -> CodePlace {
        CodePlace {
            path: path.to_string(),
            start: first.start(),
            end: last.end(),
            name: name.to_string(),
        }
    }

    /// The line the code starts on.
    pub(crate) fn line(&self) -> usize {
        self.start.line
    }

    /// Whether the code is part of longer code.
    pub(crate) fn is_part_of(&self, whole: &CodePlace) -> bool {
        let is_within = self.start >= whole.start && self.end <= whole.end;
        let is_shorter = self.start > whole.start || self.end < whole.end;
        self.path == whole.path && is_within && is_shorter
    }
}
