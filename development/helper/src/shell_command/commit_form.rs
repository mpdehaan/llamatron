// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuses a commit in another form than its two: a call of the commit target, or of git for rule files alone, with each
//! file's path typed out, the message in a heredoc, and nothing joined to it.

use std::path::{Component, Path};

use super::command_reader::{ShellCommand, StartedCommands};
use super::git_calls::GitCall;
use super::make_calls::MakeCall;
use super::shell_text::Operator;
use crate::constants::git_calls::{
    COMMIT, NOT_RULE_FILES, RULE_COMMIT_OPTIONS, RULE_FILE, RULE_FOLDER,
};
use crate::constants::make_calls::{COMMIT_TARGET, FILES_VARIABLE, FILE_PATTERNS};
use crate::text::MSG_COMMIT_FORM;
use crate::work_lanes::WorkLanes;

pub(super) fn misformed_commit(started: &StartedCommands, _: &WorkLanes) -> Option<String> {
    let mut commits = started
        .commands
        .iter()
        .filter_map(|command| files_committed(command).map(|files| (command, files)));
    let (command, files) = commits.next()?;
    let is_path = |file: &&str| !file.contains(FILE_PATTERNS);
    let is_whole = !files.is_empty() && files.iter().all(is_path);
    if is_whole && is_alone(command, started) {
        return None;
    }
    Some(command.placed(MSG_COMMIT_FORM.to_string()))
}

/// The files that a command commits, none of them where it is a call in another form; None where it does not commit.
fn files_committed(command: &ShellCommand) -> Option<Vec<&str>> {
    if let Some(call) = MakeCall::from_command(command) {
        let commits = call.targets.contains(&COMMIT_TARGET);
        return commits.then(|| files_of_target(&call));
    }
    let call = GitCall::from_command(command).filter(|call| call.name == COMMIT)?;
    let is_bare = command.arguments().len() == call.arguments.len() + 1;
    let files = call
        .arguments
        .strip_prefix(&RULE_COMMIT_OPTIONS.map(String::from));
    let files = files.filter(|files| is_bare && files.iter().all(|file| is_rule_file(file)));
    let files = files.unwrap_or_default();
    Some(files.iter().map(String::as_str).collect())
}

fn files_of_target<'command>(call: &MakeCall<'command>) -> Vec<&'command str> {
    match call.variables.as_slice() {
        [(FILES_VARIABLE, files)] if call.targets == [COMMIT_TARGET] => {
            files.split_whitespace().collect()
        }
        _ => Vec::new(),
    }
}

/// Whether a command is the only one, typed out, with its message in a heredoc and no other redirect.
fn is_alone(command: &ShellCommand, started: &StartedCommands) -> bool {
    let is_joined = started
        .operators
        .iter()
        .any(|placed| placed.operator != Operator::NewLine);
    let has_message = command.heredocs == 1 && command.redirects == 1;
    let is_written_out = command.is_typed_out && command.assignments.is_empty();
    started.commands.len() == 1 && !is_joined && has_message && is_written_out
}

/// Whether a path from the top folder names a rule file that is committed without the check, never climbing out of the
/// folder that it names.
fn is_rule_file(path: &str) -> bool {
    let climbs = Path::new(path)
        .components()
        .any(|part| part == Component::ParentDir);
    let is_in_folder = path.starts_with(RULE_FOLDER) && !NOT_RULE_FILES.contains(&path);
    !climbs && (is_in_folder || path == RULE_FILE)
}
