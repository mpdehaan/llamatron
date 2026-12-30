// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the programs that a Python script starts, and the scripts beside it that it imports.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::python_text::{python_tokens, PlacedToken, PythonToken};
use crate::constants::python_text::{
    AS, DEFINE, FROM, HIDING_FUNCTIONS, HIDING_MODULES, IMPORT, PYTHON_ENDING, SHELL_ARGUMENT,
    SHELL_FUNCTIONS, SPLIT, STARTING_MODULES, TRUE,
};
use crate::constants::shell_text::{LINE_END, UNREAD};

pub(super) enum PythonStart {
    Words(Vec<String>),
    /// A line handed to a shell.
    Line(String),
    /// A program that is not written out in the call.
    Unread,
}

/// Each program that a script starts, with the line of its call.
pub(super) fn started_by_python(text: &str) -> Vec<(usize, PythonStart)> {
    let tokens = python_tokens(text);
    let imports = Imports::from_tokens(&tokens);
    let mut started = Vec::new();
    for at in 0..tokens.len() {
        if !imports.is_import(at) {
            let start = start_at(&tokens, at, &imports);
            started.extend(start.map(|start| (tokens[at].line, start)));
        }
    }
    started
}

/// The files beside a script that it imports.
pub(super) fn imported_scripts(text: &str, script: &Path) -> Vec<PathBuf> {
    let folder = script.parent().unwrap_or(script);
    let imports = Imports::from_tokens(&python_tokens(text));
    let paths = imports
        .imported
        .iter()
        .map(|module| folder.join(module.replace('.', "/")));
    let files = paths.map(|path| path.with_extension(PYTHON_ENDING));
    files.filter(|file| file.is_file()).collect()
}

/// What a script imports: each module and each name of one, by the name that the script gives it.
#[derive(Default)]
struct Imports {
    modules: BTreeMap<String, String>,
    names: BTreeMap<String, String>,
    /// Every module, and every name of one, that may be a file.
    imported: Vec<String>,
    /// Where each import statement starts and ends among the tokens.
    statements: Vec<(usize, usize)>,
}

impl Imports {
    fn from_tokens(tokens: &[PlacedToken]) -> Imports {
        let mut imports = Imports::default();
        let mut at = 0;
        while at < tokens.len() {
            let is_start = at == 0 || is_statement_end(&tokens[at - 1].token);
            let is_import = [IMPORT, FROM].map(|word| is_name(tokens, at, word));
            if is_start && is_import.contains(&true) {
                let end = statement_end(tokens, at);
                imports.read(&tokens[at..end]);
                imports.statements.push((at, end));
                at = end;
            } else {
                at += 1;
            }
        }
        imports
    }

    fn is_import(&self, at: usize) -> bool {
        self.statements
            .iter()
            .any(|(start, end)| (*start..*end).contains(&at))
    }

    /// Read `import MODULE as NAME, ...` or `from MODULE import NAME as NAME, ...`.
    fn read(&mut self, statement: &[PlacedToken]) {
        let is_from = is_name(statement, 0, FROM);
        let mut parts = statement[1..]
            .split(|placed| matches!(&placed.token, PythonToken::Name(name) if name == IMPORT));
        let module = parts.next().map(dotted_name).unwrap_or_default();
        if !is_from {
            self.read_modules(&statement[1..]);
            return;
        }
        let names = parts.next().unwrap_or_default();
        let has_every_name = names
            .iter()
            .any(|name| name.token == PythonToken::Mark('*'));
        let every_name = functions_of(&module).filter(|_| has_every_name);
        for name in every_name.unwrap_or_default() {
            self.names
                .insert((*name).into(), format!("{module}.{name}"));
        }
        for (name, given) in listed_names(names) {
            let whole = format!("{module}.{name}");
            self.imported.extend([module.clone(), whole.clone()]);
            self.names.insert(given, whole);
        }
    }

    fn read_modules(&mut self, tokens: &[PlacedToken]) {
        for (module, given) in listed_names(tokens) {
            self.imported.push(module.clone());
            let top = module.split('.').next().unwrap_or_default().to_string();
            // `import os.path` gives the script the name `os`.
            if given == module {
                self.modules.insert(top.clone(), top);
            } else {
                self.modules.insert(given, module);
            }
        }
    }
}

fn is_name(tokens: &[PlacedToken], at: usize, wanted: &str) -> bool {
    name_at(tokens, at) == Some(wanted)
}

fn name_at(tokens: &[PlacedToken], at: usize) -> Option<&str> {
    tokens.get(at)?.name()
}

fn is_mark(tokens: &[PlacedToken], at: usize, wanted: char) -> bool {
    let token = tokens.get(at).map(|placed| &placed.token);
    token == Some(&PythonToken::Mark(wanted))
}

fn is_statement_end(token: &PythonToken) -> bool {
    matches!(token, PythonToken::Mark(LINE_END | ';' | ':'))
}

/// Where the statement that starts at a place ends; one inside parentheses goes over several lines.
fn statement_end(tokens: &[PlacedToken], start: usize) -> usize {
    let mut open = 0;
    let ends = |placed: &PlacedToken| {
        open += depth_change(&placed.token);
        open == 0 && is_statement_end(&placed.token)
    };
    let length = tokens[start..].iter().position(ends);
    length.map_or(tokens.len(), |length| start + length)
}

fn depth_change(token: &PythonToken) -> i32 {
    match token {
        PythonToken::Mark('(' | '[' | '{') => 1,
        PythonToken::Mark(')' | ']' | '}') => -1,
        _ => 0,
    }
}

/// The name that tokens write, its parts joined by points, up to `as`.
fn dotted_name(tokens: &[PlacedToken]) -> String {
    let mut name = String::new();
    for placed in tokens {
        match &placed.token {
            PythonToken::Name(part) if part == AS => break,
            PythonToken::Name(part) => name.push_str(part),
            PythonToken::Mark('.') => name.push('.'),
            PythonToken::Mark(_) | PythonToken::Text(_) => {}
        }
    }
    name.trim_start_matches('.').to_string()
}

/// The names of a list between commas, each with the name that the script gives it: the one after `as`, or its own.
fn listed_names(tokens: &[PlacedToken]) -> Vec<(String, String)> {
    let is_comma = |placed: &PlacedToken| placed.token == PythonToken::Mark(',');
    let items = tokens.split(is_comma).map(|item| {
        let name = dotted_name(item);
        let renamed = (0..item.len()).find(|at| is_name(item, *at, AS));
        let given = renamed.and_then(|at| name_at(item, at + 1));
        let given = given.unwrap_or(&name).to_string();
        (name, given)
    });
    items.collect()
}

/// What the call or the name at a place starts; none where it starts nothing.
fn start_at(tokens: &[PlacedToken], at: usize, imports: &Imports) -> Option<PythonStart> {
    let name = name_at(tokens, at)?;
    let after = &tokens[at + 1..];
    let is_attribute = at > 0 && is_mark(tokens, at - 1, '.');
    let is_defined = at > 0 && is_name(tokens, at - 1, DEFINE);
    let is_argument = is_mark(after, 0, '=') && !is_mark(after, 1, '=');
    if is_attribute || is_defined || is_argument {
        return None;
    }
    if is_mark(after, 0, '(') && HIDING_FUNCTIONS.contains(&name) {
        return Some(PythonStart::Unread);
    }
    if let Some(whole) = imports.names.get(name) {
        let (module, function) = whole.rsplit_once('.')?;
        return start_of(module, function, after);
    }
    let module = imports.modules.get(name)?;
    match after {
        [dot, function, rest @ ..] if dot.token == PythonToken::Mark('.') => {
            start_of(module, function.name().unwrap_or_default(), rest)
        }
        _ => (functions_of(module).is_some()).then_some(PythonStart::Unread),
    }
}

/// The functions of a module that start programs; none for a module that has none.
fn functions_of(module: &str) -> Option<&'static [&'static str]> {
    let (_, functions) = STARTING_MODULES.iter().find(|(name, _)| *name == module)?;
    Some(functions)
}

/// What a function of a module starts, with the tokens after its name.
fn start_of(module: &str, function: &str, after: &[PlacedToken]) -> Option<PythonStart> {
    if HIDING_MODULES.contains(&module) {
        return Some(PythonStart::Unread);
    }
    if !functions_of(module)?.contains(&function) {
        return None;
    }
    let is_call = is_mark(after, 0, '(');
    let arguments = if is_call { call_arguments(after) } else { &[] };
    let start = call_start(function, arguments);
    Some(start.unwrap_or(PythonStart::Unread))
}

/// The tokens inside the parentheses that the tokens start with, the ends of lines among them left out by no reader.
fn call_arguments(tokens: &[PlacedToken]) -> &[PlacedToken] {
    let mut open = 0;
    let closes = |placed: &PlacedToken| {
        open += depth_change(&placed.token);
        open == 0
    };
    let end = tokens.iter().position(closes).unwrap_or(tokens.len());
    tokens.get(1..end).unwrap_or_default()
}

/// What a call starts; none where its program is not written out.
fn call_start(function: &str, arguments: &[PlacedToken]) -> Option<PythonStart> {
    let items = items_of(arguments);
    let first = items.first()?;
    let has_shell =
        |item: &&[PlacedToken]| is_name(item, 0, SHELL_ARGUMENT) && has_name(item, TRUE);
    let is_line = SHELL_FUNCTIONS.contains(&function) || items.iter().any(has_shell);
    if is_mark(first, 0, '[') {
        let words = list_words(first);
        let is_written_out = |word: &&String| !word.contains(UNREAD);
        words.first().filter(is_written_out)?;
        return (!is_line).then_some(PythonStart::Words(words));
    }
    let text = text_of(first)?;
    if is_line {
        return Some(PythonStart::Line(text));
    }
    if has_name(first, SPLIT) {
        let words = text.split_whitespace().map(str::to_string);
        return Some(PythonStart::Words(words.collect()));
    }
    let is_argument = |item: &&&[PlacedToken]| !is_mark(item, 1, '=');
    let after = items[1..].iter().filter(is_argument);
    let mut words = vec![text];
    words.extend(after.map(|item| text_of(item).unwrap_or(UNREAD.into())));
    Some(PythonStart::Words(words))
}

fn has_name(tokens: &[PlacedToken], wanted: &str) -> bool {
    (0..tokens.len()).any(|at| is_name(tokens, at, wanted))
}

/// The arguments of a call, or the items of a list, without the ends of lines around them.
fn items_of(tokens: &[PlacedToken]) -> Vec<&[PlacedToken]> {
    let mut open = 0;
    let ends = |placed: &PlacedToken| {
        open += depth_change(&placed.token);
        open == 0 && placed.token == PythonToken::Mark(',')
    };
    let items = tokens.split(ends).map(without_line_ends);
    items.filter(|item| !item.is_empty()).collect()
}

fn without_line_ends(tokens: &[PlacedToken]) -> &[PlacedToken] {
    let is_in_item = |placed: &PlacedToken| placed.token != PythonToken::Mark(LINE_END);
    let start = tokens.iter().position(is_in_item);
    let end = tokens.iter().rposition(is_in_item);
    match (start, end) {
        (Some(start), Some(end)) => &tokens[start..=end],
        _ => &[],
    }
}

/// The words of a list, and one more that is not written out where something is added to the list.
fn list_words(tokens: &[PlacedToken]) -> Vec<String> {
    let inside = call_arguments(tokens);
    let items = items_of(inside);
    // The list's own two brackets are around what is inside it.
    let is_whole = tokens.len() - 1 == inside.len() + 1;
    let mut words: Vec<String> = items
        .into_iter()
        .map(|item| text_of(item).unwrap_or(UNREAD.into()))
        .collect();
    words.extend((!is_whole).then(|| UNREAD.into()));
    words
}

/// The text that tokens start with, those after one another joined, and `UNREAD` where something is added to it; none
/// where they start with something else.
fn text_of(tokens: &[PlacedToken]) -> Option<String> {
    let texts = tokens.iter().map_while(|placed| match &placed.token {
        PythonToken::Text(text) => Some(text.as_str()),
        PythonToken::Mark(LINE_END) => Some(""),
        PythonToken::Name(_) | PythonToken::Mark(_) => None,
    });
    let texts: Vec<&str> = texts.collect();
    let is_whole = texts.len() == tokens.len() || has_name(tokens, SPLIT);
    let added = if is_whole { "" } else { &UNREAD.to_string() };
    (!texts.is_empty()).then(|| texts.concat() + added)
}
