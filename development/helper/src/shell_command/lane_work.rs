// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Work that fills the computer's cores (a build, a test, a check, a comparison, a landing), which the hook refuses
//! where it is started from the worktree of a lane that is not open.

use std::path::{Path, PathBuf};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::scripts::script_lines;
use super::{
    command_folder, commands_in_folders, file_name, letters_of, program_and_arguments, resolved,
    without_heredoc_bodies,
};
use crate::constants::lane_work::{
    COMMAND_OPTION, ENDS_GROUP, LANE_WORK, LEADING_WORDS, LINE_JOIN, SHELLS, VALUE_OPTION,
};
use crate::constants::shell_command::{INTERPRETERS, OPTION_START, WORD_AND_NEXT};
use crate::subcommands::Subcommand;
use crate::text::MSG_LANE_NOT_OPEN;
use crate::work_lanes::WorkLanes;

/// A program that builds, tests, checks, compares or lands: always, or where one of its arguments says so.
pub(crate) struct LaneWork {
    program: &'static str,
    when: DoneWhen,
}

/// When a program does such work: whatever it is given, where an argument starts with one of some words, or where an
/// argument is one of this tool's subcommands that run the program.
pub(crate) enum DoneWhen {
    Always,
    Given(&'static [&'static str]),
    RunsProgram,
}

impl LaneWork {
    pub(crate) const fn new(program: &'static str, when: DoneWhen) -> LaneWork {
        LaneWork { program, when }
    }

    /// Whether a program, by its name without its path, does such work with its arguments.
    fn is_started_by(&self, program: &str, arguments: &[String]) -> bool {
        program == self.program
            && match self.when {
                DoneWhen::Always => true,
                DoneWhen::Given(words) => arguments
                    .iter()
                    .any(|argument| words.iter().any(|word| argument.starts_with(word))),
                DoneWhen::RunsProgram => arguments
                    .iter()
                    .filter_map(|argument| Subcommand::named(argument))
                    .any(Subcommand::runs_program),
            }
    }
}

/// Why a command run from a folder is refused as work from a lane that is not open; None from an open lane, from the
/// main checkout, and for a command that only reads or writes.
pub(super) fn closed_lane(command: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    let mut found = FoundWork::new(lanes);
    found.read_line(command, folder);
    let lane = found
        .folders
        .iter()
        .filter_map(|folder| lanes.lane_of(folder))
        .find(|lane| !lanes.is_open(lane))?;
    Some(named(MSG_LANE_NOT_OPEN, &[(fill::NAME, lane.into())]))
}

/// The folders in which a command starts such work, found by reading the command, the line it hands to a shell, and
/// each script of a scratch folder it runs, once.
struct FoundWork<'lanes> {
    lanes: &'lanes WorkLanes,
    scripts: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl<'lanes> FoundWork<'lanes> {
    fn new(lanes: &'lanes WorkLanes) -> Self {
        Self {
            lanes,
            scripts: Vec::new(),
            folders: Vec::new(),
        }
    }

    /// Read each command of a line run from a folder, a line ending in a backslash going on in the next.
    fn read_line(&mut self, line: &str, folder: &Path) {
        let line = without_heredoc_bodies(&line.replace(LINE_JOIN, " "));
        for command in commands_in_folders(&line, folder) {
            self.read_command(&command.words, &command.folder);
        }
    }

    /// Read one command's words: such work itself, a script, or what starts another command, such as `sh`, `time` or
    /// the `do` of a loop, with its options.
    fn read_command(&mut self, words: &[String], folder: &Path) {
        let Some((program, arguments)) = program_and_arguments(words) else {
            return;
        };
        let program = program.trim_end_matches(ENDS_GROUP);
        let name = file_name(program);
        if starts_another(name) {
            let (options, rest) = arguments.split_at(option_count(arguments));
            let has_line = SHELLS.contains(&name) && options.iter().any(|word| hands_a_line(word));
            match rest.first() {
                Some(line) if has_line => self.read_line(line, folder),
                _ => self.read_command(rest, folder),
            }
        } else if LANE_WORK
            .iter()
            .any(|work| work.is_started_by(name, arguments))
        {
            self.folders.push(command_folder(words, folder));
        } else {
            self.read_script(&resolved(program, folder), folder);
        }
    }

    /// Read a script run from a folder, where it is a file of a scratch folder that was not read yet.
    fn read_script(&mut self, script: &Path, folder: &Path) {
        if !self.lanes.is_in_scratch(script) || self.scripts.iter().any(|read| read == script) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(script) else {
            return;
        };
        self.scripts.push(script.to_path_buf());
        for line in script_lines(script, &text) {
            self.read_line(&line, folder);
        }
    }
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

/// Whether an option hands a shell a command line, not a script: `-c`, or a group of letters holding it, such as
/// `-lc`.
fn hands_a_line(option: &str) -> bool {
    letters_of(option).contains(COMMAND_OPTION)
}
