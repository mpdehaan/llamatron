// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuses each command whose program is not in the table of those that may run, or is given a use that the table does
//! not allow, saying what to run in its place.

use std::path::{Path, PathBuf};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::command_reader::{ShellCommand, StartedCommands};
use super::program_options::letters_of;
use super::program_starts::{ProgramStart, StartedBy};
use super::{file_name, resolved};
use crate::constants::allowed_programs::{
    ALLOWED_PROGRAMS, OPTION_START, REFUSED_PROGRAMS, REFUSED_SCRIPTS, SYSTEM_FOLDERS,
};
use crate::constants::builds::TRIAL_BUILDS;
use crate::constants::shell_text::UNREAD;
use crate::constants::subcommands::PROGRAM;
use crate::text::{MSG_BUILT_PROGRAM, MSG_NOT_ALLOWED, MSG_NOT_WRITTEN_OUT, MSG_SCRIPT_BY_PATH};
use crate::work_lanes::WorkLanes;
use crate::workspace::BUILD_OUTPUT;

/// Why a use of a program is refused; none where it is allowed.
pub(crate) type UseRefusal = fn(&ShellCommand, &WorkLanes) -> Option<String>;

pub(crate) enum AllowedUse {
    Any,
    /// Any use without these options, with what is said of one that has one of them.
    Without(&'static [&'static str], &'static str),
    /// Any use whose options are all among these, with what is said of another.
    WithOptions(&'static [&'static str], &'static str),
    Judged(UseRefusal),
}

pub(crate) struct AllowedProgram {
    names: &'static [&'static str],
    uses: AllowedUse,
    started_by: StartedBy,
}

impl AllowedProgram {
    pub(crate) const fn new(names: &'static [&'static str], uses: AllowedUse) -> Self {
        Self {
            names,
            uses,
            started_by: StartedBy::Nothing,
        }
    }

    pub(crate) const fn starting(mut self, started_by: StartedBy) -> Self {
        self.started_by = started_by;
        self
    }

    pub(super) fn starts(&self, arguments: &[String]) -> Vec<ProgramStart> {
        self.started_by.starts(arguments)
    }

    fn use_refusal(&self, command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
        let arguments = command.arguments();
        let (is_refused, refusal) = match &self.uses {
            AllowedUse::Any => return None,
            AllowedUse::Judged(judge) => return judge(command, lanes),
            AllowedUse::Without(refused, refusal) => {
                let is_given = |option: &&str| has_option(arguments, option);
                (refused.iter().any(is_given), refusal)
            }
            AllowedUse::WithOptions(allowed, refusal) => {
                let is_other = |word: &String| is_option(word) && !allowed.contains(&word.as_str());
                (arguments.iter().any(is_other), refusal)
            }
        };
        is_refused.then(|| (*refusal).to_string())
    }
}

fn is_option(word: &str) -> bool {
    word.starts_with(OPTION_START)
}

/// Whether an option is among the arguments, alone, with its value after a `=`, or, where it is one letter, in a group.
fn has_option(arguments: &[String], option: &str) -> bool {
    let letter = Some(letters_of(option)).filter(|letters| letters.len() == 1);
    arguments.iter().any(|argument| {
        let name = argument.split('=').next().unwrap_or_default();
        name == option || letter.is_some_and(|letter| letters_of(argument).contains(letter))
    })
}

/// A program or a script that is refused by its name, with one of these words as its first argument, or with any where
/// there are none, and what to run in its place.
pub(crate) struct RefusedProgram {
    names: &'static [&'static str],
    words: &'static [&'static str],
    refusal: &'static str,
}

impl RefusedProgram {
    pub(crate) const fn new(
        names: &'static [&'static str],
        words: &'static [&'static str],
        refusal: &'static str,
    ) -> Self {
        Self {
            names,
            words,
            refusal,
        }
    }

    fn is_run_by(&self, name: &str, arguments: &[String]) -> bool {
        let has_word = |word: &&str| arguments.iter().any(|argument| argument == word);
        self.names.contains(&name) && (self.words.is_empty() || self.words.iter().any(has_word))
    }
}

/// What to run in the place of a script that is refused by its name.
pub(super) fn script_replacement(script: &str) -> Option<&'static str> {
    replacement(&REFUSED_SCRIPTS, file_name(script), &[])
}

fn replacement(
    refused: &'static [RefusedProgram],
    name: &str,
    arguments: &[String],
) -> Option<&'static str> {
    let found = refused
        .iter()
        .find(|program| program.is_run_by(name, arguments))?;
    Some(found.refusal)
}

/// The row of the table that a command's program is in: by its name alone, by its path in a folder of the system's, or
/// by the path of a build of the helper.
pub(super) fn allowed_program(command: &ShellCommand) -> Option<&'static AllowedProgram> {
    let program = command.program();
    let name = match program.rsplit_once('/') {
        None => program,
        Some((folder, name)) if SYSTEM_FOLDERS.contains(&folder) => name,
        Some((_, name)) if name == PROGRAM && is_built(&program_path(command)) => name,
        Some(_) => return None,
    };
    ALLOWED_PROGRAMS
        .iter()
        .find(|program| program.names.contains(&name))
}

fn program_path(command: &ShellCommand) -> PathBuf {
    resolved(command.program(), &command.folder)
}

/// Whether a path is in a folder that cargo builds into.
pub(super) fn is_built(path: &Path) -> bool {
    let mut parts = path.components();
    parts.any(|part| part.as_os_str() == BUILD_OUTPUT)
        || path
            .ancestors()
            .any(|folder| folder.ends_with(TRIAL_BUILDS))
}

/// Why a command, or one that it starts, is refused by the table; none where it allows all of them.
pub(super) fn unlisted_program(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    let refused = |command: &ShellCommand| {
        let refusal = command_refusal(command, started, lanes)?;
        Some(command.placed(refusal))
    };
    started
        .commands
        .iter()
        .find_map(refused)
        .or_else(|| started.unread.first().cloned())
}

fn command_refusal(
    command: &ShellCommand,
    started: &StartedCommands,
    lanes: &WorkLanes,
) -> Option<String> {
    let program = command.program();
    if program.is_empty() || started.functions.contains(program) {
        return None;
    }
    match allowed_program(command) {
        Some(row) => row.use_refusal(command, lanes),
        None => Some(program_refusal(command)),
    }
}

fn program_refusal(command: &ShellCommand) -> String {
    let program = command.program();
    let name = file_name(program);
    let refusal = if program.contains(UNREAD) {
        MSG_NOT_WRITTEN_OUT
    } else if let Some(refusal) = replacement(&REFUSED_PROGRAMS, name, command.arguments()) {
        refusal
    } else if let Some(refusal) = script_replacement(program) {
        refusal
    } else if program != name && is_built(&program_path(command)) {
        MSG_BUILT_PROGRAM
    } else if program != name {
        MSG_SCRIPT_BY_PATH
    } else {
        MSG_NOT_ALLOWED
    };
    named(refusal, &[(fill::NAME, program.into())])
}
