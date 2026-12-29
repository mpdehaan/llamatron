// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every command a line starts: those typed on it, those that another command of it starts, such as the `git` of
//! `env git status` or of `sh -c 'git status'`, and those of its command substitutions, such as `"$(git status)"`.

use std::path::{Path, PathBuf};

use super::substitutions::{split_substitutions, SplitLine};
use super::{
    commands_in_folders, file_name, letters_of, option_count, program_and_arguments,
    without_heredoc_bodies,
};
use crate::constants::lane_work::{COMMAND_OPTION, LINE_JOIN, STARTERS};
use crate::constants::shell_command::SUBSTITUTED;

/// One command that a line starts: its words, and the folder it runs in.
pub(super) struct StartedCommand {
    pub(super) words: Vec<String>,
    pub(super) folder: PathBuf,
}

/// Programs, or words of the shell, that start another command: their names, their options that take the word after
/// them as their value, and what of the words after those options they start.
pub(crate) struct CommandStarter {
    names: &'static [&'static str],
    value_options: &'static [&'static str],
    starts: Started,
}

/// What a starter starts: the command that its words are, past a number of them, such as the seconds of `timeout`; the
/// line that its words are, joined; or, by an option, the line that its first word is, and else the script it names.
pub(crate) enum Started {
    WordsAfter(usize),
    JoinedWords,
    LineOrScript,
}

impl CommandStarter {
    pub(crate) const fn new(
        names: &'static [&'static str],
        value_options: &'static [&'static str],
        starts: Started,
    ) -> Self {
        Self {
            names,
            value_options,
            starts,
        }
    }

    /// Every command started by this starter with its arguments, run from a folder.
    fn commands(&self, arguments: &[String], folder: &Path) -> Vec<StartedCommand> {
        let (options, rest) = arguments.split_at(option_count(arguments, self.value_options));
        let line = match self.starts {
            Started::WordsAfter(count) => {
                return command_and_started(rest.get(count..).unwrap_or_default(), folder);
            }
            Started::JoinedWords => rest.join(" "),
            Started::LineOrScript if options.iter().any(|word| hands_a_line(word)) => {
                rest.first().cloned().unwrap_or_default()
            }
            Started::LineOrScript => return command_and_started(rest, folder),
        };
        commands_started_by(&without_heredoc_bodies(&line), folder)
    }
}

/// Every command started by a line, its heredocs' bodies left out, that runs from a folder; a line that ends in a
/// backslash continues in the next.
pub(super) fn commands_started_by(line: &str, folder: &Path) -> Vec<StartedCommand> {
    let SplitLine {
        line,
        mut substitutions,
    } = split_substitutions(&line.replace(LINE_JOIN, " "));
    let mut started = Vec::new();
    for command in commands_in_folders(&line, folder) {
        started.extend(command_and_started(&command.words, &command.folder));
        let marks = command.text.matches(SUBSTITUTED).count();
        for substitution in substitutions.drain(..marks.min(substitutions.len())) {
            started.extend(commands_started_by(&substitution, &command.folder));
        }
    }
    started
}

/// One command, and after it every command that it starts.
fn command_and_started(words: &[String], folder: &Path) -> Vec<StartedCommand> {
    let Some((program, arguments)) = program_and_arguments(words) else {
        return Vec::new();
    };
    let mut started = vec![StartedCommand {
        words: words.to_vec(),
        folder: folder.to_path_buf(),
    }];
    let name = file_name(program);
    if let Some(starter) = STARTERS
        .iter()
        .find(|starter| starter.names.contains(&name))
    {
        started.extend(starter.commands(arguments, folder));
    }
    started
}

/// Whether an option hands a shell a command line, not a script: `-c`, or a group of letters that contains it, such as
/// `-lc`.
fn hands_a_line(option: &str) -> bool {
    letters_of(option).contains(COMMAND_OPTION)
}
