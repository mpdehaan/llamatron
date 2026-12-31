// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuses a command that is given the file in which the tool records the open lane, and one that changes what the
//! check records of its runs, so that no pass is on record that no test made.

use std::path::{Path, PathBuf};

use super::command_reader::{ShellCommand, StartedCommands};
use super::program_options::{has_option, plain_arguments};
use super::written_files::typed_changed_paths;
use super::{file_name, resolved};
use crate::constants::allowed_programs::{COPIER, PATTERN_FIRST};
use crate::constants::check_runs::{CHECK_RUNS, PASSES, RUN_FOLDERS, TEST_TIMES};
use crate::constants::made_paths::{MAKES_LAST, REMOVER};
use crate::constants::make_calls::FILE_PATTERNS;
use crate::constants::shell_command::SCRATCH;
use crate::constants::shell_text::UNREAD;
use crate::text::{MSG_CHECK_RECORD, MSG_LANE_RECORD, MSG_NOT_WRITTEN_OUT};
use crate::work_lanes::WorkLanes;

/// What the check records of its runs, by its path from the top folder of a copy of the repository.
const CHECK_RECORDS: [&str; 4] = [PASSES, TEST_TIMES, CHECK_RUNS, RUN_FOLDERS];
/// The name of whatever a folder contains, and the options with which `cp` copies folders.
const ANY_NAME: &str = "*";
const COPIES_FOLDERS: [&str; 3] = ["-r", "-R", "-a"];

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

/// Why a command may not change what the check records, or a typed one a path that the hook cannot read from its start.
pub(super) fn changed_check_record(started: &StartedCommands, _: &WorkLanes) -> Option<String> {
    started.commands.iter().find_map(|command| {
        let written = written_paths(command);
        let place = |path: &&str| resolved(path, &command.folder);
        let is_changed_whole = |path: &PathBuf| is_in_record(path) || contains_record(path);
        let refusal = if written.iter().any(|path| path.starts_with(UNREAD)) {
            MSG_NOT_WRITTEN_OUT
        } else if written.iter().map(place).any(|path| is_in_record(&path))
            || whole_places(command).iter().any(is_changed_whole)
        {
            MSG_CHECK_RECORD
        } else {
            return None;
        };
        Some(command.placed(refusal.to_string()))
    })
}

/// The paths that a command is told to change, and those that it writes into; of a script's command those alone that
/// the hook can read whole, since a script works out its paths from what it is given.
fn written_paths(command: &ShellCommand) -> Vec<&str> {
    let mut paths = typed_changed_paths(command);
    paths.extend(command.writes_into.iter().map(String::as_str));
    paths.retain(|path| command.is_typed() || !path.contains(UNREAD));
    paths
}

/// Why an editing tool may not write a file: it is a record of the tools.
pub(super) fn written_record(file: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    let path = resolved(file, folder);
    if path == lanes.record() {
        return Some(MSG_LANE_RECORD.to_string());
    }
    is_in_record(&path).then(|| MSG_CHECK_RECORD.to_string())
}

/// The places that a command changes with all that is in them: what `rm` removes, and each folder that `cp` and `mv` may
/// put into another, at its new place there.
fn whole_places(command: &ShellCommand) -> Vec<PathBuf> {
    let given = plain_arguments(command.arguments(), &[]);
    let place = |path: &&str| resolved(path, &command.folder);
    let program = file_name(command.program());
    if program == REMOVER {
        return given.iter().map(place).collect();
    }
    let has_folders = |option: &&str| has_option(command.arguments(), option);
    let puts_folders = MAKES_LAST.contains(&program)
        && (program != COPIER || COPIES_FOLDERS.iter().any(has_folders));
    let Some((into, put)) = given.split_last().filter(|_| puts_folders) else {
        return Vec::new();
    };
    let into = place(into);
    let name_of = |path: &&str| match file_name(path) {
        "" | "." => ANY_NAME.to_string(),
        name => name.to_string(),
    };
    put.iter().map(|path| into.join(name_of(path))).collect()
}

/// Whether a path is a record of the check or is inside one.
fn is_in_record(path: &Path) -> bool {
    shared_names(path).any(|(path_names, record_names)| path_names >= record_names)
}

/// Whether a path is a folder above a record of the check, from the scratch folder on.
fn contains_record(path: &Path) -> bool {
    shared_names(path).any(|(path_names, record_names)| path_names < record_names)
}

/// For each record that a path may lead to or into, how many names the path has from its scratch folder on, and how many
/// the record has.
fn shared_names(path: &Path) -> impl Iterator<Item = (usize, usize)> {
    let names = path.components();
    let names: Vec<String> = names
        .map(|name| name.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    let starts = (0..names.len()).filter(|at| names[*at] == SCRATCH);
    let led: Vec<(usize, usize)> = starts
        .flat_map(|start| {
            let path_names = &names[start..];
            CHECK_RECORDS.iter().filter_map(|record| {
                let record_names = || record.split('/');
                let mut both = path_names.iter().zip(record_names());
                let is_led = both.all(|(given, name)| may_name(given, name));
                is_led.then(|| (path_names.len(), record_names().count()))
            })
        })
        .collect();
    led.into_iter()
}

/// Whether a name as it is typed, which may have marks that the shell fills in, may be a record's name or, where the
/// record's ends with a point, start with it and end with a number.
fn may_name(given: &str, name: &str) -> bool {
    let is_start = name.ends_with('.');
    let is_filled_in = |mark: char| mark == UNREAD || FILE_PATTERNS.contains(&mark);
    let (Some(first), Some(last)) = (given.find(is_filled_in), given.rfind(is_filled_in)) else {
        return given == name || (is_start && given.starts_with(name));
    };
    let start = &given[..first];
    let end = given[last..].trim_start_matches(is_filled_in);
    let is_end = if is_start {
        end.chars().all(|mark| mark.is_ascii_digit())
    } else {
        name.ends_with(end)
    };
    is_end && (name.starts_with(start) || (is_start && start.starts_with(name)))
}
