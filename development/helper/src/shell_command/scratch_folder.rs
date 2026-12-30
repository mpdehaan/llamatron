// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the hook refuses to make in the scratch folder of a copy of the repository: a new file or folder directly in it
//! that development/made_paths.tsv does not list.

use std::path::Path;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::{
    commands_in_folders, file_name, program_and_arguments, redirect_targets, resolved, tee_target,
    unquoted, without_heredoc_bodies, ShellCommand,
};
use crate::constants::made_paths::{MAKES_EACH, MAKES_LAST};
use crate::constants::shell_command::{OPTION_START, SCRATCH};
use crate::made_paths::is_listed;
use crate::text::MSG_NOT_LISTED;
use crate::work_lanes::WorkLanes;

/// Why a command run from a folder makes something in a scratch folder that is not in the list; None where none of its
/// commands does.
pub(super) fn unlisted_target(command: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    let line = without_heredoc_bodies(command);
    let refused = |command: &ShellCommand<'_>| {
        let targets = targets_of(command);
        targets
            .iter()
            .find_map(|target| unlisted_path(target, &command.folder, lanes))
    };
    commands_in_folders(&line, folder).iter().find_map(refused)
}

/// Why nothing may be written at a path from a folder: it is in a scratch folder, in a file or folder directly in it
/// that is not there yet and not in the list. None where it is elsewhere.
pub(super) fn unlisted_path(path: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    let found = resolved(path, folder);
    let copy = lanes.copy_of(&found);
    let inside = found.strip_prefix(copy.join(SCRATCH)).ok()?;
    let made = Path::new(SCRATCH).join(inside.components().next()?);
    let is_new = !copy.join(&made).exists();
    (is_new && !is_listed(&made)).then(|| named(MSG_NOT_LISTED, &[(fill::PATH, path.into())]))
}

/// The paths that one command writes into: what its redirects and `tee` name, and what a program that makes files or
/// folders is given.
fn targets_of(command: &ShellCommand<'_>) -> Vec<String> {
    let bare = unquoted(command.text);
    let mut targets = redirect_targets(&bare);
    targets.extend(tee_target(&bare));
    let Some((program, arguments)) = program_and_arguments(&command.words) else {
        return targets;
    };
    let mut given = arguments.to_vec();
    given.retain(|word| !word.starts_with(OPTION_START));
    let program = file_name(program);
    if MAKES_EACH.contains(&program) {
        targets.extend(given);
    } else if MAKES_LAST.contains(&program) {
        targets.extend(given.pop());
    }
    targets
}
