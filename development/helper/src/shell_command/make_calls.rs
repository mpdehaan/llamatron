// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Judges a call of make: it runs targets of the repository's own makefiles, with the variables that they take; what
//! follows a build or a check does not hide whether it failed; and only an open lane builds and tests.

use std::path::PathBuf;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::command_reader::{is_assignment, PlacedOperator, ShellCommand, StartedCommands};
use super::shell_text::Operator;
use super::{file_name, resolved};
use crate::constants::allowed_programs::OPTION_START;
use crate::constants::make_calls::{
    ALONE_TARGETS, CHECK_TARGETS, ENVIRONMENT, FILE_OPTION, LANE_WORK, MAKE, MAKEFILE, MAKEFILES,
    PLAIN_OPTIONS, PRINT_OPTIONS, PUSH_TARGET, SHELL_MARKS, TARGET_VARIABLES,
};
use crate::constants::shell_command::FOLDER_OPTION;
use crate::constants::shell_text::{SETTERS, UNREAD};
use crate::text::{
    MSG_FOLLOWED, MSG_LANE_NOT_OPEN, MSG_MAKE_FORM, MSG_MAKE_VARIABLE, MSG_NOT_WRITTEN_OUT,
    MSG_SET_FOR_MAKE,
};
use crate::work_lanes::WorkLanes;

pub(super) struct MakeCall<'command> {
    folder: PathBuf,
    makefile: &'command str,
    pub(super) targets: Vec<&'command str>,
    pub(super) variables: Vec<(&'command str, &'command str)>,
    has_other_options: bool,
    /// Whether the call only prints what the targets would run.
    only_prints: bool,
}

impl<'command> MakeCall<'command> {
    /// The call that a command is; none where it is another program's.
    pub(super) fn from_command(command: &'command ShellCommand) -> Option<MakeCall<'command>> {
        if file_name(command.program()) != MAKE {
            return None;
        }
        let mut call = MakeCall {
            folder: command.folder.clone(),
            makefile: MAKEFILE,
            targets: Vec::new(),
            variables: Vec::new(),
            has_other_options: false,
            only_prints: false,
        };
        let mut arguments = command.arguments().iter().map(String::as_str);
        while let Some(argument) = arguments.next() {
            match argument {
                FOLDER_OPTION => {
                    let folder = arguments.next().unwrap_or_default();
                    call.folder = resolved(folder, &call.folder);
                }
                FILE_OPTION => call.makefile = arguments.next().unwrap_or_default(),
                _ => call.read_argument(argument),
            }
        }
        Some(call)
    }

    fn read_argument(&mut self, argument: &'command str) {
        let is_digit = |character: char| character.is_ascii_digit();
        if argument.starts_with(OPTION_START) {
            let option = argument.trim_end_matches(is_digit);
            self.only_prints |= PRINT_OPTIONS.contains(&option);
            self.has_other_options |=
                !PLAIN_OPTIONS.contains(&option) && !PRINT_OPTIONS.contains(&option);
        } else if let Some(variable) = argument.split_once('=').filter(|_| is_assignment(argument))
        {
            self.variables.push(variable);
        } else if !argument.chars().all(is_digit) {
            self.targets.push(argument);
        }
    }

    fn has_target(&self, wanted: &str) -> bool {
        self.targets.contains(&wanted)
    }

    /// Whether the call runs targets of a copy of the repository, from that copy's top folder.
    fn runs_own_targets(&self, lanes: &WorkLanes) -> bool {
        let file = resolved(self.makefile, &self.folder);
        let copy = lanes.copy_of(&self.folder);
        let is_own = MAKEFILES.iter().any(|makefile| copy.join(makefile) == file);
        self.folder == copy && is_own && !self.has_other_options
    }

    /// The variable that no target takes, or whose value a target's shell would read as more than text.
    fn refused_variable(&self) -> Option<&str> {
        let is_refused = |(name, value): &&(&str, &str)| {
            !TARGET_VARIABLES.contains(name) || value.contains(SHELL_MARKS)
        };
        let (name, _) = self.variables.iter().find(is_refused)?;
        Some(name)
    }

    fn is_lane_work(&self) -> bool {
        let is_work = |target: &&str| LANE_WORK.iter().any(|start| target.starts_with(start));
        let is_work = self.has_target(PUSH_TARGET) || self.targets.iter().any(is_work);
        is_work && !self.only_prints
    }
}

pub(crate) fn make_refusal(command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
    let call = MakeCall::from_command(command)?;
    if call.targets.iter().any(|target| target.contains(UNREAD)) {
        return Some(MSG_NOT_WRITTEN_OUT.to_string());
    }
    if !call.runs_own_targets(lanes) {
        return Some(MSG_MAKE_FORM.to_string());
    }
    let variable = call.refused_variable()?;
    Some(named(MSG_MAKE_VARIABLE, &[(fill::NAME, variable.into())]))
}

/// Why a line with a call of make may not set a variable of the shell for it: make and what it starts would read it,
/// which changes what a target runs.
pub(super) fn set_for_make(started: &StartedCommands, _: &WorkLanes) -> Option<String> {
    let calls_make = |command: &ShellCommand| file_name(command.program()) == MAKE;
    let mut typed = started.typed();
    typed.any(calls_make).then_some(())?;
    let set_by = |command: &ShellCommand| {
        let program = file_name(command.program());
        let is_set = |word: &&String| {
            SETTERS.contains(&program) || (program == ENVIRONMENT && is_assignment(word))
        };
        let own = command.assignments.first().filter(|_| calls_make(command));
        own.or_else(|| command.arguments().iter().find(is_set))
            .cloned()
    };
    let set = started.typed().find_map(set_by)?;
    let name = set.split('=').next().unwrap_or_default();
    Some(named(MSG_SET_FOR_MAKE, &[(fill::NAME, name.into())]))
}

/// Why a build, a test, a check, a comparison or a landing is refused: it is started in the worktree of a lane that is
/// not open.
pub(super) fn closed_lane(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    let calls = started
        .commands
        .iter()
        .filter_map(MakeCall::from_command)
        .filter(MakeCall::is_lane_work);
    let mut used = calls.filter_map(|call| lanes.lane_of(&call.folder));
    let lane = used.find(|lane| !lanes.is_open(lane))?;
    Some(named(
        MSG_LANE_NOT_OPEN,
        &[(fill::NAME, lane.as_str().into())],
    ))
}

/// Why what follows a build, the check or a push hides whether it failed: another command that runs in any case, or, of
/// the check, a pipe that its output goes into. A command after `&&` runs only where the one before it passed.
pub(super) fn followed(started: &StartedCommands, _: &WorkLanes) -> Option<String> {
    let (_, hidden) = started
        .commands
        .iter()
        .enumerate()
        .find(|(at, command)| command.is_typed() && is_failure_hidden(command, *at, started))?;
    let is_variable = |word: &&String| is_assignment(word);
    let words = hidden.words.iter().filter(|word| !is_variable(word));
    let call = words.map(String::as_str).collect::<Vec<_>>().join(" ");
    Some(named(MSG_FOLLOWED, &[(fill::NAME, call.as_str().into())]))
}

fn is_failure_hidden(command: &ShellCommand, at: usize, started: &StartedCommands) -> bool {
    let Some(call) = MakeCall::from_command(command) else {
        return false;
    };
    let has_any = |targets: &[&str]| targets.iter().any(|target| call.has_target(target));
    let is_check = has_any(&CHECK_TARGETS);
    if call.only_prints || !(is_check || has_any(&ALONE_TARGETS)) {
        return false;
    }
    let is_after =
        |placed: &&PlacedOperator| placed.group == command.group && placed.commands_before > at;
    let mut after = started.operators.iter().filter(is_after);
    let is_piped = after
        .clone()
        .next()
        .is_some_and(|placed| placed.operator == Operator::Pipe);
    let is_hiding =
        |placed: &PlacedOperator| matches!(placed.operator, Operator::Next | Operator::IfFailed);
    (is_piped && is_check) || after.any(is_hiding)
}
