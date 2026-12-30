// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The marks and the words of the shell's own language, by which the hook reads a command.

use crate::shell_command::shell_text::Operator;

pub(crate) const LINE_END: char = '\n';
pub(crate) const TAB: char = '\t';
pub(crate) const BLANKS: [char; 3] = [' ', TAB, '\r'];
pub(crate) const LINE_JOIN: &str = "\\\n";
pub(crate) const WORD_ENDS: [char; 11] =
    [' ', TAB, '\r', LINE_END, ';', '&', '|', '<', '>', '(', ')'];
/// The longer marks first, since each starts with a shorter one.
pub(crate) const OPERATORS: [(&str, Operator); 11] = [
    ("&&", Operator::IfPassed),
    ("||", Operator::IfFailed),
    (";;", Operator::CaseEnd),
    (";&", Operator::CaseEnd),
    (";|", Operator::CaseEnd),
    ("|&", Operator::Pipe),
    (";", Operator::Next),
    ("&", Operator::Background),
    ("|", Operator::Pipe),
    ("(", Operator::Open),
    (")", Operator::Close),
];
pub(crate) const ARITHMETIC: &str = "((";
pub(crate) const ARRAY_START: &str = "=";
/// The characters that a backslash escapes inside double quotes.
pub(crate) const DOLLAR_ESCAPES: [char; 5] = ['$', '`', '"', '\\', '\n'];
/// What a `$` is followed by where it is a variable that the running shell sets, such as `$1` and `$?`.
pub(crate) const SHELL_VARIABLES: [char; 17] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '@', '*', '#', '?', '$', '!', '-',
];

pub(crate) const HERE_STRING: &str = "<<<";
pub(crate) const HEREDOC: &str = "<<";
pub(crate) const TABS_STRIPPED: &str = "-";
pub(crate) const OUTPUT_BOTH: &str = "&>";
pub(crate) const REDIRECT_MARKS: [char; 5] = ['<', '>', '&', '|', '!'];
pub(crate) const INPUT_MARKS: [&str; 2] = ["<", "<&"];
pub(crate) const CLOSED_DESCRIPTOR: &str = "-";

/// The words after which a command starts.
pub(crate) const OPENING_WORDS: [&str; 9] = [
    "if", "while", "until", "then", "elif", "else", "do", "!", "{",
];
pub(crate) const DO: &str = "do";
pub(crate) const BLOCK_START: &str = "{";
pub(crate) const CLOSING_WORDS: [&str; 3] = ["fi", "done", "}"];
pub(crate) const LOOPS: [&str; 2] = ["for", "select"];
pub(crate) const CASE: &str = "case";
pub(crate) const IN: &str = "in";
pub(crate) const CASE_END: &str = "esac";
pub(crate) const FUNCTION: &str = "function";
pub(crate) const TEST_START: &str = "[[";
pub(crate) const TEST_END: &str = "]]";

/// What is in a word in the place of what only the running shell can work out: a character that Unicode reserves for
/// something put in a text.
pub(crate) const UNREAD: char = '\u{FFFC}';

pub(crate) const CHANGE_FOLDER: &str = "cd";
pub(crate) const PREVIOUS_FOLDER: &str = "-";
/// The shell's commands that set the variables that they are given as `NAME=VALUE`.
pub(crate) const SETTERS: [&str; 6] = [
    "export", "local", "typeset", "declare", "readonly", "integer",
];
/// The shell's commands that change the variables that they name in a way that only the running shell knows.
pub(crate) const VARIABLE_CHANGERS: [&str; 5] =
    ["read", "unset", "mapfile", "readarray", "getopts"];
pub(crate) const WORKING_FOLDER: &str = "PWD";
pub(crate) const HOME: &str = "HOME";
/// The start of a path in the home folder.
pub(crate) const HOME_START: &str = "~/";
