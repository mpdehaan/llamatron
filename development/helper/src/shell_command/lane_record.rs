// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuses a command that is given the file in which the tool records the open lane, which a command of the tool says.

use super::command_reader::{ShellCommand, StartedCommands};
use super::program_options::plain_arguments;
use super::{file_name, resolved};
use crate::constants::allowed_programs::PATTERN_FIRST;
use crate::text::MSG_LANE_RECORD;
use crate::work_lanes::WorkLanes;

pub(super) fn used_lane_record(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    let record = lanes.record();
    let is_given_record = |command: &&ShellCommand| {
        files_of(command).any(|file| resolved(file, &command.folder) == record)
    };
    let command = started.commands.iter().find(is_given_record)?;
    Some(command.placed(MSG_LANE_RECORD.to_string()))
}

/// The files that a command may be given: every argument that is no option, but the pattern that some programs have
/// before their files, and those that it writes into.
fn files_of(command: &ShellCommand) -> impl Iterator<Item = &str> {
    let has_pattern = PATTERN_FIRST.contains(&file_name(command.program()));
    plain_arguments(command.arguments(), &[])
        .into_iter()
        .skip(usize::from(has_pattern))
        .chain(command.writes_into.iter().map(String::as_str))
}
