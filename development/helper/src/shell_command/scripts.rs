// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The commands a saved script starts, read from its text: a shell script's own, and those a Python script hands to
//! the system.

use std::path::Path;

use super::words_of;
use crate::constants::lane_work::PYTHON_ENDING;
use crate::constants::shell_command::{DOUBLE_QUOTE, SINGLE_QUOTE};

/// The start of a comment, in a shell's script and in Python's.
const COMMENT: char = '#';
/// What a list of a Python script starts with, what ends it, and what stands between its items.
const LIST_START: char = '[';
const LIST_END: char = ']';
const BETWEEN_ITEMS: [char; 2] = [',', '\n'];
/// The ends of the names of Python's functions that start a command, each with the `(` of its call, a command's line
/// their first argument: `os.system`, and `run`, `call`, `check_call`, `check_output` and `Popen` of `subprocess`.
const COMMAND_CALLS: [&str; 5] = ["system(", "run(", "call(", "check_output(", "Popen("];
/// What may follow a text in a call: the next argument, or the call's end.
const TEXT_FOLLOWERS: [char; 2] = [',', ')'];

/// The command lines a script starts, by its path and its text, its lines that are comments left out.
pub(super) fn script_lines(path: &Path, text: &str) -> Vec<String> {
    let is_comment = |line: &&str| line.trim_start().starts_with(COMMENT);
    let code: Vec<&str> = text.lines().filter(|line| !is_comment(line)).collect();
    let code = code.join("\n");
    if path.to_string_lossy().ends_with(PYTHON_ENDING) {
        return python_lines(&code);
    }
    vec![code]
}

/// The command lines a Python script may start: each of its lists read as a program and its arguments, and each text
/// handed to a function that starts a command.
fn python_lines(code: &str) -> Vec<String> {
    let after_starts = code.split(LIST_START).skip(1);
    let lists = after_starts.filter_map(|after| after.split(LIST_END).next());
    let lists = lists.map(|items| items.replace(BETWEEN_ITEMS, " "));
    let calls = COMMAND_CALLS
        .iter()
        .flat_map(|call| code.split(call).skip(1));
    lists.chain(calls.filter_map(first_text)).collect()
}

/// The text that is a call's first argument, from what follows the call's `(`: None where another value is.
fn first_text(arguments: &str) -> Option<String> {
    // The letters before a text's quotes, such as the `f` of `f"..."`, are no part of it.
    let text = arguments
        .trim_start()
        .trim_start_matches(char::is_alphabetic);
    if !text.starts_with([SINGLE_QUOTE, DOUBLE_QUOTE]) {
        return None;
    }
    let first = words_of(text).into_iter().next()?;
    Some(first.trim_end_matches(TEXT_FOLLOWERS).to_string())
}
