// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every command a line starts: those typed on it, and those that another command of it starts, such as the `git` of
//! `env git status` or of `sh -c 'git status'`.

use std::path::{Path, PathBuf};

use super::{
    commands_in_folders, file_name, letters_of, program_and_arguments, without_heredoc_bodies,
};
use crate::constants::lane_work::{COMMAND_OPTION, LEADING_WORDS, LINE_JOIN, SHELLS, VALUE_OPTION};
use crate::constants::shell_command::{INTERPRETERS, OPTION_START, WORD_AND_NEXT};

/// One command that a line starts: its words, and the folder it runs in.
pub(super) struct StartedCommand {
    pub(super) words: Vec<String>,
    pub(super) folder: PathBuf,
}

/// Every command started by a line, its heredocs' bodies left out, that runs from a folder; a line that ends in a
/// backslash continues in the next.
pub(super) fn commands_started_by(line: &str, folder: &Path) -> Vec<StartedCommand> {
    commands_in_folders(&line.replace(LINE_JOIN, " "), folder)
        .iter()
        .flat_map(|command| command_and_started(&command.words, &command.folder))
        .collect()
}

/// One command, and after it every command that it starts: the line handed to a shell, or what comes after a word that
/// starts another, such as `time` or the `do` of a loop, and its options.
fn command_and_started(words: &[String], folder: &Path) -> Vec<StartedCommand> {
    let Some((program, arguments)) = program_and_arguments(words) else {
        return Vec::new();
    };
    let mut started = vec![StartedCommand {
        words: words.to_vec(),
        folder: folder.to_path_buf(),
    }];
    let name = file_name(program);
    if starts_another(name) {
        let (options, rest) = arguments.split_at(option_count(arguments));
        let has_line = SHELLS.contains(&name) && options.iter().any(|word| hands_a_line(word));
        started.extend(match rest.first() {
            Some(line) if has_line => commands_started_by(&without_heredoc_bodies(line), folder),
            _ => command_and_started(rest, folder),
        });
    }
    started
}

/// Whether a program starts the command, or runs the script, handed to it.
fn starts_another(name: &str) -> bool {
    [&LEADING_WORDS[..], &SHELLS, &INTERPRETERS]
        .iter()
        .any(|names| names.contains(&name))
}

/// How many of a program's arguments are its options, each with its value where it takes one.
fn option_count(arguments: &[String]) -> usize {
    match arguments {
        [option, _, rest @ ..] if letters_of(option).ends_with(VALUE_OPTION) => {
            WORD_AND_NEXT + option_count(rest)
        }
        [option, rest @ ..] if option.starts_with(OPTION_START) => 1 + option_count(rest),
        _ => 0,
    }
}

/// Whether an option hands a shell a command line, not a script: `-c`, or a group of letters that contains it, such as
/// `-lc`.
fn hands_a_line(option: &str) -> bool {
    letters_of(option).contains(COMMAND_OPTION)
}
