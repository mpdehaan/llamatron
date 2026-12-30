// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds what a program's arguments make it start: another command, a line handed to a shell, or a script.

use super::command_reader::is_assignment;
use super::program_options::{letters_of, split_options};
use crate::constants::allowed_programs::{
    ASKING_LETTERS, FOUND_COMMANDS, FOUND_COMMAND_ENDS, LINE_LETTER, PYTHON_INLINE_OPTION,
    PYTHON_MODULE_OPTION, PYTHON_VALUE_OPTIONS, SHELL_VALUE_OPTIONS, SYNTAX_LETTER,
    XARGS_VALUE_OPTIONS,
};
use crate::constants::shell_text::UNREAD;

pub(crate) enum ProgramStart {
    Words(Vec<String>),
    Line(String),
    ShellScript(String),
    PythonScript(String),
}

/// How the commands that a program starts are found among its arguments.
pub(crate) enum StartedBy {
    Nothing,
    /// The words after the options, of which these take a value, and after this many other words.
    WordsAfter(&'static [&'static str], usize),
    Arguments(fn(&[String]) -> Vec<ProgramStart>),
}

impl StartedBy {
    pub(super) fn starts(&self, arguments: &[String]) -> Vec<ProgramStart> {
        match self {
            StartedBy::Nothing => Vec::new(),
            StartedBy::WordsAfter(value_options, count) => {
                let (_, rest) = split_options(arguments, value_options);
                command_of(rest.get(*count..).unwrap_or_default())
            }
            StartedBy::Arguments(starts) => starts(arguments),
        }
    }
}

/// The command that words are, the variables set before it left out; none where there is no word more.
fn command_of(words: &[String]) -> Vec<ProgramStart> {
    let is_setting = |word: &&String| is_assignment(word);
    let assigned = words.iter().take_while(is_setting).count();
    let words = words[assigned..].to_vec();
    if words.is_empty() {
        return Vec::new();
    }
    vec![ProgramStart::Words(words)]
}

/// The command of `command`, which with `-v` only says what a name is.
pub(crate) fn command_words(arguments: &[String]) -> Vec<ProgramStart> {
    let (options, rest) = split_options(arguments, &[]);
    let is_asking = |option: &String| letters_of(option).contains(ASKING_LETTERS);
    if options.iter().any(is_asking) {
        return Vec::new();
    }
    command_of(rest)
}

/// The command of `xargs`, which adds words that it reads.
pub(crate) fn xargs_words(arguments: &[String]) -> Vec<ProgramStart> {
    let (_, rest) = split_options(arguments, &XARGS_VALUE_OPTIONS);
    if rest.is_empty() {
        return Vec::new();
    }
    let mut words = rest.to_vec();
    words.push(UNREAD.into());
    command_of(&words)
}

/// The commands that `find` runs on what it finds.
pub(crate) fn found_file_commands(arguments: &[String]) -> Vec<ProgramStart> {
    let mut starts = Vec::new();
    for (at, argument) in arguments.iter().enumerate() {
        if FOUND_COMMANDS.contains(&argument.as_str()) {
            let is_inside = |word: &&String| !FOUND_COMMAND_ENDS.contains(&word.as_str());
            let after = arguments[at + 1..].iter().take_while(is_inside);
            starts.extend(command_of(&after.cloned().collect::<Vec<_>>()));
        }
    }
    starts
}

pub(crate) fn joined_line(arguments: &[String]) -> Vec<ProgramStart> {
    vec![ProgramStart::Line(arguments.join(" "))]
}

/// The line that `trap` runs when the shell ends or gets a signal.
pub(crate) fn trapped_line(arguments: &[String]) -> Vec<ProgramStart> {
    let (_, rest) = split_options(arguments, &[]);
    let line = rest.first().map(|line| ProgramStart::Line(line.clone()));
    line.into_iter().collect()
}

pub(crate) fn sourced_script(arguments: &[String]) -> Vec<ProgramStart> {
    let script = arguments.first().cloned().map(ProgramStart::ShellScript);
    script.into_iter().collect()
}

/// What a shell is given.
pub(super) enum ShellInput<'arguments> {
    Line(&'arguments str),
    Script(&'arguments str),
    /// A script whose syntax alone is checked.
    Syntax,
    /// Commands from standard input.
    Nothing,
}

pub(super) fn shell_input(arguments: &[String]) -> ShellInput<'_> {
    let (options, rest) = split_options(arguments, &SHELL_VALUE_OPTIONS);
    let has_letter = |letter: char| {
        let mut letters = options.iter().map(|option| letters_of(option));
        letters.any(|letters| letters.contains(letter))
    };
    match rest.first() {
        Some(line) if has_letter(LINE_LETTER) => ShellInput::Line(line),
        Some(_) if has_letter(SYNTAX_LETTER) => ShellInput::Syntax,
        Some(script) => ShellInput::Script(script),
        None => ShellInput::Nothing,
    }
}

pub(crate) fn shell_start(arguments: &[String]) -> Vec<ProgramStart> {
    match shell_input(arguments) {
        ShellInput::Line(line) => vec![ProgramStart::Line(line.into())],
        ShellInput::Script(script) => vec![ProgramStart::ShellScript(script.into())],
        ShellInput::Syntax | ShellInput::Nothing => Vec::new(),
    }
}

/// The script that Python runs; none where it is given its code another way, or none at all.
pub(super) fn python_script(arguments: &[String]) -> Option<&str> {
    let (options, rest) = split_options(arguments, &PYTHON_VALUE_OPTIONS);
    let is_code =
        |option: &String| option == PYTHON_INLINE_OPTION || option == PYTHON_MODULE_OPTION;
    if options.iter().any(is_code) {
        return None;
    }
    rest.first().map(String::as_str)
}

pub(crate) fn python_start(arguments: &[String]) -> Vec<ProgramStart> {
    let script = python_script(arguments);
    let start = script.map(|script| ProgramStart::PythonScript(script.into()));
    start.into_iter().collect()
}
