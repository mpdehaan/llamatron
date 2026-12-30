// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Judges what a command uses a program of the table for, where only some uses of it are allowed: the shells and
//! Python, awk, kill, the programs that change files, and the helper.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use llamatron_checks::command_line::HELP_OPTION;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::allowed_programs::{is_built, script_replacement};
use super::command_reader::ShellCommand;
use super::program_options::{plain_arguments, split_options, value_of};
use super::program_starts::{python_script, shell_input, ShellInput};
use super::written_files::changed_paths;
use super::{file_name, resolved};
use crate::constants::allowed_programs::{
    AWK_FILE_OPTION, AWK_SYSTEM, AWK_VALUE_OPTIONS, PYTHON_ASKING_OPTIONS, PYTHON_INLINE_OPTION,
    PYTHON_VALUE_OPTIONS, READING_SUBCOMMANDS, SHELL_ENDING, TOOL_FOLDERS,
};
use crate::constants::designs_folder::DESIGNS;
use crate::constants::python_text::PYTHON_ENDING;
use crate::constants::shell_command::{FOLDER_OPTION, SCRATCH, SCRIPTS};
use crate::constants::shell_text::{LINE_END, UNREAD};
use crate::constants::subcommands::PROGRAM;
use crate::subcommands::is_reader;
use crate::text::{
    MSG_AWK_RUNS, MSG_BUILT_PROGRAM, MSG_HELPER_CHANGES, MSG_KILL_FORM, MSG_NOT_WRITTEN_OUT,
    MSG_OUTSIDE_PLACES, MSG_PYTHON_INLINE, MSG_UNSAVED_SCRIPT,
};
use crate::work_lanes::WorkLanes;

pub(crate) fn shell_refusal(command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
    match shell_input(command.arguments()) {
        ShellInput::Line(_) | ShellInput::Syntax => None,
        ShellInput::Script(script) => Script::new(script, SHELL_ENDING).refusal(command, lanes),
        ShellInput::Nothing => Some(unsaved(command)),
    }
}

pub(crate) fn sourced_refusal(command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
    let Some(script) = command.arguments().first() else {
        return Some(unsaved(command));
    };
    Script::new(script, SHELL_ENDING).refusal(command, lanes)
}

pub(crate) fn python_refusal(command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
    let arguments = command.arguments();
    let (options, _) = split_options(arguments, &PYTHON_VALUE_OPTIONS);
    let is_asking = |option: &String| PYTHON_ASKING_OPTIONS.contains(&option.as_str());
    if options.iter().any(|option| option == PYTHON_INLINE_OPTION) {
        return Some(MSG_PYTHON_INLINE.to_string());
    }
    if options.iter().any(is_asking) {
        return None;
    }
    match python_script(arguments) {
        Some(script) => Script::new(script, PYTHON_ENDING).refusal(command, lanes),
        None => Some(unsaved(command)),
    }
}

fn unsaved(command: &ShellCommand) -> String {
    let program = command.program();
    named(MSG_UNSAVED_SCRIPT, &[(fill::NAME, program.into())])
}

/// A script that a command runs, and the ending that a script of its language has.
struct Script<'command> {
    path: &'command str,
    ending: &'static str,
}

impl<'command> Script<'command> {
    fn new(path: &'command str, ending: &'static str) -> Self {
        Self { path, ending }
    }

    /// Why a command may not run this script: it is saved elsewhere, or is given a built program.
    fn refusal(&self, command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
        if let Some(refusal) = script_replacement(self.path) {
            return Some(refusal.to_string());
        }
        if self.path.contains(UNREAD) {
            return Some(MSG_NOT_WRITTEN_OUT.to_string());
        }
        let path = resolved(self.path, &command.folder);
        let scripts = lanes.copy_of(&path).join(SCRATCH).join(SCRIPTS);
        let has_ending = path.extension().is_some_and(|given| given == self.ending);
        if !(path.starts_with(scripts) && has_ending) {
            return Some(unsaved(command));
        }
        let program = handed_program(command)?;
        Some(named(
            MSG_BUILT_PROGRAM,
            &[(fill::NAME, program.as_str().into())],
        ))
    }
}

/// The built program, other than the helper, that a command is given as an argument or in a variable.
fn handed_program(command: &ShellCommand) -> Option<String> {
    let values = command.assignments.iter().chain(command.arguments());
    let mut values = values.map(|value| value.split('=').next_back().unwrap_or(value));
    let is_program = |value: &&str| {
        let path = resolved(value, &command.folder);
        is_built(&path) && file_name(value) != PROGRAM && is_executable(&path)
    };
    values.find(is_program).map(str::to_string)
}

fn is_executable(path: &Path) -> bool {
    /// The bits of a file's mode that let its owner, its group and others run it.
    const RUN_BITS: u32 = 0o111;
    let about = std::fs::metadata(path).ok();
    about.is_some_and(|about| about.is_file() && about.permissions().mode() & RUN_BITS != 0)
}

/// Why awk may not run its program: it starts a command, which the hook cannot judge.
pub(crate) fn awk_refusal(command: &ShellCommand, _: &WorkLanes) -> Option<String> {
    let arguments = command.arguments();
    let text = match value_of(arguments, AWK_FILE_OPTION) {
        Some(file) => std::fs::read_to_string(resolved(file, &command.folder)).unwrap_or_default(),
        None => plain_arguments(arguments, &AWK_VALUE_OPTIONS)
            .first()
            .map_or_else(String::new, |text| (*text).to_string()),
    };
    starts_from_awk(&text).then(|| MSG_AWK_RUNS.to_string())
}

/// Whether an awk program calls `system`, or has a `|` that is no `||`, outside its texts, patterns and comments.
fn starts_from_awk(program: &str) -> bool {
    let code = awk_code(program);
    let calls = code.split(AWK_SYSTEM).skip(1);
    let is_called = calls
        .map(str::trim_start)
        .any(|after| after.starts_with('('));
    is_called || code.replace("||", " ").contains('|')
}

/// An awk program with its texts, its patterns and its comments left out.
fn awk_code(program: &str) -> String {
    let mut code = String::new();
    let mut characters = program.chars();
    while let Some(character) = characters.next() {
        // A `/` after a value divides, and starts a pattern everywhere else.
        let after_value = |last: char| last.is_alphanumeric() || "_)]$".contains(last);
        let divides = code.trim_end().ends_with(after_value);
        let end = match character {
            '"' => '"',
            '/' if !divides => '/',
            '#' => LINE_END,
            _ => {
                code.push(character);
                continue;
            }
        };
        while let Some(inside) = characters.next().filter(|inside| *inside != end) {
            if inside == '\\' {
                characters.next();
            }
        }
        code.push(' ');
    }
    code
}

/// Why kill is refused: it is not given the ids of processes, or of the shell's own jobs.
pub(crate) fn kill_refusal(command: &ShellCommand, _: &WorkLanes) -> Option<String> {
    let given = plain_arguments(command.arguments(), &["-s"]);
    let is_process = |word: &&str| {
        let number = word.trim_start_matches('%');
        let is_number = !number.is_empty() && number.chars().all(|digit| digit.is_ascii_digit());
        word.contains(UNREAD) || is_number
    };
    let is_list = command.arguments().iter().any(|option| option == "-l");
    let is_allowed = is_list || (!given.is_empty() && given.iter().all(is_process));
    (!is_allowed).then(|| MSG_KILL_FORM.to_string())
}

/// Why a program that changes files is refused: a path that it changes is in no place that the rules allow.
pub(crate) fn place_refusal(command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
    let outside = changed_paths(command)
        .into_iter()
        .find(|path| !is_in_places(&resolved(path, &command.folder), lanes))?;
    Some(named(
        MSG_OUTSIDE_PLACES,
        &[
            (fill::NAME, command.program().into()),
            (fill::PATH, outside.into()),
        ],
    ))
}

/// Whether a path is in the repository, the designs folder, or a folder of Claude's own tools.
fn is_in_places(path: &Path, lanes: &WorkLanes) -> bool {
    let text = path.to_string_lossy();
    path.starts_with(lanes.main())
        || path.starts_with(lanes.main().with_file_name(DESIGNS))
        || TOOL_FOLDERS.iter().any(|start| text.starts_with(start))
}

/// Why the helper is refused: its subcommand does more than read.
pub(crate) fn helper_refusal(command: &ShellCommand, _: &WorkLanes) -> Option<String> {
    let arguments = command.arguments();
    let given = plain_arguments(arguments, &[FOLDER_OPTION]);
    let subcommand = *given.first()?;
    if subcommand.contains(UNREAD) {
        return Some(MSG_NOT_WRITTEN_OUT.to_string());
    }
    let is_reading = READING_SUBCOMMANDS.contains(&subcommand)
        || is_reader(subcommand)
        || arguments.iter().any(|word| word == HELP_OPTION);
    let name = [(fill::NAME, subcommand.into())];
    (!is_reading).then(|| named(MSG_HELPER_CHANGES, &name))
}
