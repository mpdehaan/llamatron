// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads a shell's text into its words, operators and redirects, as the shell reads it: quotes, escapes, comments,
//! heredocs, variables, and the commands of a substitution, which are read in the same way.

use super::character_reader::CharacterReader;
use crate::constants::shell_text::{
    ARITHMETIC, ARRAY_START, BLANKS, CASE, CASE_END, CLOSED_DESCRIPTOR, DOLLAR_ESCAPES, HEREDOC,
    HERE_STRING, INPUT_MARKS, LINE_END, LINE_JOIN, OPENING_WORDS, OPERATORS, OUTPUT_BOTH,
    REDIRECT_MARKS, SHELL_VARIABLES, TAB, TABS_STRIPPED, WORD_ENDS,
};

#[derive(Clone)]
pub(super) enum WordPart {
    Text(String),
    Variable(String),
    Commands(Vec<Token>),
    /// What only the running shell can work out, such as `$1` or `${name%.rs}`.
    Unread,
}

#[derive(Clone, Default)]
pub(super) struct ShellWord {
    pub(super) parts: Vec<WordPart>,
    pub(super) is_quoted: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operator {
    NewLine,
    Next,
    IfPassed,
    IfFailed,
    Pipe,
    Background,
    CaseEnd,
    PatternEnd,
    Open,
    Close,
}

#[derive(Clone)]
pub(super) enum Redirect {
    Into(ShellWord),
    From(ShellWord),
    Heredoc(ShellWord),
}

#[derive(Clone)]
pub(super) enum TokenKind {
    Word(ShellWord),
    Operator(Operator),
    Redirect(Redirect),
}

#[derive(Clone)]
pub(super) struct Token {
    pub(super) kind: TokenKind,
    pub(super) line: usize,
}

impl ShellWord {
    fn push(&mut self, character: char) {
        if let Some(WordPart::Text(text)) = self.parts.last_mut() {
            text.push(character);
        } else {
            self.parts.push(WordPart::Text(character.into()));
        }
    }

    /// The word where it is text alone, outside quotes, as a word of the shell's own is written.
    pub(super) fn plain_text(&self) -> Option<&str> {
        match self.parts.as_slice() {
            [WordPart::Text(text)] if !self.is_quoted => Some(text),
            _ => None,
        }
    }

    /// Add what only the running shell can work out, with the commands that it runs to do so.
    fn push_unread(&mut self, parts: Vec<WordPart>) {
        let is_commands = |part: &WordPart| matches!(part, WordPart::Commands(_));
        self.parts.push(WordPart::Unread);
        self.parts.extend(parts.into_iter().filter(is_commands));
    }
}

/// What a `)` ends, other than the substitution being read.
enum Enclosing {
    Group,
    Case,
}

struct PendingHeredoc {
    token: usize,
    end: ShellWord,
    strips_tabs: bool,
}

#[derive(Default)]
struct TokenGroup {
    tokens: Vec<Token>,
    enclosing: Vec<Enclosing>,
    heredocs: Vec<PendingHeredoc>,
}

impl TokenGroup {
    fn starts_command(&self) -> bool {
        match self.tokens.last().map(|token| &token.kind) {
            Some(TokenKind::Word(word)) => word
                .plain_text()
                .is_some_and(|text| OPENING_WORDS.contains(&text)),
            _ => true,
        }
    }
}

pub(super) fn read_tokens(text: &str) -> Vec<Token> {
    let mut reader = ShellReader::new(text);
    let mut tokens = Vec::new();
    // The shell reads no further than a `)` that ends nothing; what is after it is read all the same, and judged.
    while reader.text.peek(0).is_some() {
        tokens.extend(reader.read_group());
    }
    tokens
}

/// The parts of a text that is read as if it were in double quotes, such as a heredoc's.
fn quoted_parts(text: &str) -> Vec<WordPart> {
    let mut word = ShellWord::default();
    ShellReader::new(text).read_quoted(&mut word, None);
    word.parts
}

struct ShellReader {
    text: CharacterReader,
}

impl ShellReader {
    fn new(text: &str) -> Self {
        Self {
            text: CharacterReader::new(text),
        }
    }

    /// Read to the `)` that ends the group, or to the end of the text.
    fn read_group(&mut self) -> Vec<Token> {
        let mut group = TokenGroup::default();
        loop {
            self.skip_blanks();
            let Some(character) = self.text.peek(0) else {
                break;
            };
            if character == ')' && group.enclosing.is_empty() {
                self.text.next();
                break;
            }
            self.read_token(character, &mut group);
        }
        group.tokens
    }

    fn skip_blanks(&mut self) {
        let is_blank = |character: char| BLANKS.contains(&character);
        while self.text.take(LINE_JOIN) || !self.text.take_while(is_blank).is_empty() {}
    }

    fn read_token(&mut self, character: char, group: &mut TokenGroup) {
        let line = self.text.line();
        let kind = match character {
            '#' => {
                self.text.take_while(|character| character != LINE_END);
                None
            }
            LINE_END => {
                self.text.next();
                self.read_heredocs(group);
                Some(TokenKind::Operator(Operator::NewLine))
            }
            _ if self.is_redirect() => self.read_redirect(group).map(TokenKind::Redirect),
            '(' if self.arithmetic_length().is_some() => {
                Some(TokenKind::Word(self.read_arithmetic()))
            }
            _ => self
                .read_operator(group)
                .map(TokenKind::Operator)
                .or_else(|| self.read_command_word(group).map(TokenKind::Word)),
        };
        group.tokens.extend(kind.map(|kind| Token { kind, line }));
    }

    fn read_operator(&mut self, group: &mut TokenGroup) -> Option<Operator> {
        let (_, operator) = OPERATORS
            .into_iter()
            .find(|(mark, _)| self.text.take(mark))?;
        if operator == Operator::Open {
            group.enclosing.push(Enclosing::Group);
        }
        if operator == Operator::Close {
            if matches!(group.enclosing.last(), Some(Enclosing::Case)) {
                return Some(Operator::PatternEnd);
            }
            group.enclosing.pop();
        }
        Some(operator)
    }

    /// Read a word; none where it is the number of a redirect's descriptor, such as the 2 of `2>&1`.
    fn read_command_word(&mut self, group: &mut TokenGroup) -> Option<ShellWord> {
        let word = self.read_word();
        let text = word.plain_text().unwrap_or_default();
        if text == CASE && group.starts_command() {
            group.enclosing.push(Enclosing::Case);
        } else if text == CASE_END && group.starts_command() {
            group.enclosing.pop();
        }
        let is_number = !text.is_empty() && text.chars().all(|digit| digit.is_ascii_digit());
        let is_descriptor = is_number && matches!(self.text.peek(0), Some('<' | '>'));
        (!is_descriptor).then_some(word)
    }

    fn read_word(&mut self) -> ShellWord {
        let mut word = ShellWord::default();
        while let Some(character) = self.text.peek(0) {
            let is_group = character == '(' && self.text.peek(1) != Some(')');
            if self.is_process_substitution() {
                self.text.next();
                self.text.next();
                word.parts.push(WordPart::Commands(self.read_group()));
            } else if is_group {
                self.read_word_group(&mut word);
            } else if WORD_ENDS.contains(&character) {
                break;
            } else {
                self.read_character(&mut word);
            }
        }
        word
    }

    fn is_process_substitution(&self) -> bool {
        matches!(self.text.peek(0), Some('<' | '>')) && self.text.peek(1) == Some('(')
    }

    /// Read a `(` inside a word: a command after `=` alone, a list of values after `NAME=`, and else a part of a pattern.
    fn read_word_group(&mut self, word: &mut ShellWord) {
        self.text.next();
        let is_command = word.plain_text() == Some(ARRAY_START);
        let tokens = self.read_group();
        if is_command {
            word.parts.push(WordPart::Commands(tokens));
            return;
        }
        let words = tokens.into_iter().filter_map(|token| match token.kind {
            TokenKind::Word(word) => Some(word.parts),
            TokenKind::Operator(_) | TokenKind::Redirect(_) => None,
        });
        word.push_unread(words.flatten().collect());
    }

    fn read_character(&mut self, word: &mut ShellWord) {
        match self.text.next() {
            Some('\'') => {
                word.is_quoted = true;
                word.parts.push(WordPart::Text(self.text.take_to('\'')));
            }
            Some('"') => {
                word.is_quoted = true;
                word.parts.push(WordPart::Text(String::new()));
                self.read_quoted(word, Some('"'));
            }
            Some('\\') => {
                let escaped = self.text.next().filter(|escaped| *escaped != LINE_END);
                word.is_quoted |= escaped.is_some();
                if let Some(escaped) = escaped {
                    word.push(escaped);
                }
            }
            Some(character) => self.read_expanded(character, word),
            None => {}
        }
    }

    /// Read what is in double quotes, or in a heredoc, up to a character, or to the end of the text.
    fn read_quoted(&mut self, word: &mut ShellWord, end: Option<char>) {
        while let Some(character) = self.text.next() {
            if Some(character) == end {
                break;
            }
            let next = self.text.peek(0);
            match next.filter(|next| character == '\\' && DOLLAR_ESCAPES.contains(next)) {
                Some(escaped) => {
                    self.text.next();
                    word.push(escaped);
                }
                None => self.read_expanded(character, word),
            }
        }
    }

    /// Add a character already taken, or what a `$` or a backquote starts.
    fn read_expanded(&mut self, character: char, word: &mut ShellWord) {
        match character {
            '$' => self.read_dollar(word),
            '`' => {
                let commands = read_tokens(&self.read_backquoted());
                word.parts.push(WordPart::Commands(commands));
            }
            _ => word.push(character),
        }
    }

    fn read_backquoted(&mut self) -> String {
        let mut text = String::new();
        while let Some(character) = self.text.next().filter(|character| *character != '`') {
            let is_escape =
                character == '\\' && matches!(self.text.peek(0), Some('`' | '\\' | '$'));
            let escaped = is_escape.then(|| self.text.next()).flatten();
            text.push(escaped.unwrap_or(character));
        }
        text
    }

    fn read_dollar(&mut self, word: &mut ShellWord) {
        match self.text.peek(0) {
            Some('(') if self.arithmetic_length().is_some() => {
                word.parts.extend(self.read_arithmetic().parts);
            }
            Some('(') => {
                self.text.next();
                word.parts.push(WordPart::Commands(self.read_group()));
            }
            Some('{') => {
                self.text.next();
                self.read_braces(word);
            }
            Some('\'') if !word.is_quoted => {
                self.text.next();
                let text = self.text.take_to('\'');
                let is_read = !text.contains('\\');
                let part = is_read.then_some(WordPart::Text(text));
                word.parts.push(part.unwrap_or(WordPart::Unread));
            }
            Some(next) if next.is_ascii_alphabetic() || next == '_' => {
                let name = self.text.take_while(is_in_name);
                word.parts.push(WordPart::Variable(name));
            }
            Some(next) if SHELL_VARIABLES.contains(&next) => {
                self.text.next();
                word.parts.push(WordPart::Unread);
            }
            _ => word.push('$'),
        }
    }

    fn read_braces(&mut self, word: &mut ShellWord) {
        let mut inside = ShellWord::default();
        self.read_quoted(&mut inside, Some('}'));
        let is_name = |text: &&str| {
            text.chars().all(is_in_name) && !text.starts_with(|first: char| first.is_ascii_digit())
        };
        match inside.plain_text().filter(is_name) {
            Some(name) => word.parts.push(WordPart::Variable(name.to_string())),
            None => word.push_unread(inside.parts),
        }
    }

    /// How long the arithmetic that starts here is, such as `((1 << 2))`; none for a group inside a group.
    fn arithmetic_length(&self) -> Option<usize> {
        if !self.text.is_next(ARITHMETIC) {
            return None;
        }
        let mut open = 0;
        let ends_inner = |character: &char| {
            open += i32::from(*character == '(');
            open -= i32::from(*character == ')');
            open == 1 && *character == ')'
        };
        let inner = self.text.rest().iter().position(ends_inner)? + 1;
        (self.text.peek(inner) == Some(')')).then_some(inner + 1)
    }

    fn read_arithmetic(&mut self) -> ShellWord {
        let length = self.arithmetic_length().unwrap_or_default();
        let mut word = ShellWord::default();
        word.push_unread(quoted_parts(&self.text.take_count(length)));
        word
    }

    fn is_redirect(&self) -> bool {
        let is_mark =
            matches!(self.text.peek(0), Some('<' | '>')) || self.text.is_next(OUTPUT_BOTH);
        is_mark && !self.is_process_substitution()
    }

    /// Read a redirect; none where it only joins descriptors, such as `2>&1`.
    fn read_redirect(&mut self, group: &mut TokenGroup) -> Option<Redirect> {
        if self.text.take(HERE_STRING) {
            return Some(Redirect::From(self.read_target()));
        }
        if self.text.take(HEREDOC) {
            let strips_tabs = self.text.take(TABS_STRIPPED);
            group.heredocs.push(PendingHeredoc {
                token: group.tokens.len(),
                end: self.read_target(),
                strips_tabs,
            });
            return Some(Redirect::Heredoc(ShellWord::default()));
        }
        let is_mark = |character: char| REDIRECT_MARKS.contains(&character);
        let marks = self.text.take_while(is_mark);
        let target = self.read_target();
        let is_joined = marks.ends_with('&') && is_descriptor(&target);
        let redirect = if INPUT_MARKS.contains(&marks.as_str()) {
            Redirect::From(target)
        } else {
            Redirect::Into(target)
        };
        (!is_joined).then_some(redirect)
    }

    fn read_target(&mut self) -> ShellWord {
        self.skip_blanks();
        self.read_word()
    }

    /// Read the bodies of the heredocs that the line before opened, each into its redirect.
    fn read_heredocs(&mut self, group: &mut TokenGroup) {
        for heredoc in std::mem::take(&mut group.heredocs) {
            let body = self.read_body(&heredoc);
            let parts = if heredoc.end.is_quoted {
                vec![WordPart::Text(body)]
            } else {
                quoted_parts(&body)
            };
            let word = ShellWord {
                parts,
                is_quoted: true,
            };
            if let Some(token) = group.tokens.get_mut(heredoc.token) {
                token.kind = TokenKind::Redirect(Redirect::Heredoc(word));
            }
        }
    }

    fn read_body(&mut self, heredoc: &PendingHeredoc) -> String {
        let texts = heredoc.end.parts.iter().filter_map(|part| match part {
            WordPart::Text(text) => Some(text.as_str()),
            WordPart::Variable(_) | WordPart::Commands(_) | WordPart::Unread => None,
        });
        let end: String = texts.collect();
        let mut body = String::new();
        while self.text.peek(0).is_some() {
            let mut line = self.text.take_to(LINE_END);
            if heredoc.strips_tabs {
                line = line.trim_start_matches(TAB).to_string();
            }
            if line == end {
                break;
            }
            body.push_str(&line);
            body.push(LINE_END);
        }
        body
    }
}

fn is_in_name(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

/// Whether a redirect's target is another descriptor, or `-`, which closes one.
fn is_descriptor(target: &ShellWord) -> bool {
    let is_number =
        |text: &str| !text.is_empty() && text.chars().all(|digit| digit.is_ascii_digit());
    target
        .plain_text()
        .is_some_and(|text| text == CLOSED_DESCRIPTOR || is_number(text))
}
