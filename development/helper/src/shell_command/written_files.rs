// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuses what a typed command writes from the shell: a file that `echo`, `printf` or a heredoc writes, a file of the
//! repository, and a new file or folder directly in a scratch folder that development/made_paths.tsv does not list.

use std::path::Path;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::command_reader::{ShellCommand, StartedCommands};
use super::program_options::{letters_of, plain_arguments};
use super::{file_name, is_in_copy, resolved};
use crate::constants::allowed_programs::COPIER;
use crate::constants::made_paths::{MAKES_EACH, MAKES_LAST, REMOVER};
use crate::constants::shell_command::{
    IN_PLACE_EDITOR, IN_PLACE_OPTION, NOT_FILES, PRINTERS, SCRATCH,
};
use crate::constants::shell_text::UNREAD;
use crate::made_paths::is_listed;
use crate::text::{MSG_EDITS_IN_PLACE, MSG_NOT_LISTED, MSG_PRINTED_INTO, MSG_WRITES_INTO};
use crate::work_lanes::WorkLanes;

/// The files that a command's redirects write into, those left out whose path the hook cannot read.
fn redirect_targets(command: &ShellCommand) -> impl Iterator<Item = &str> {
    let files = command.writes_into.iter().map(String::as_str);
    files.filter(|file| !(NOT_FILES.contains(file) || file.contains(UNREAD)))
}

/// Why `echo`, `printf` or a heredoc writes into a file, even one in a scratch folder.
pub(super) fn printed_into(started: &StartedCommands, _: &WorkLanes) -> Option<String> {
    let is_printed = |command: &&ShellCommand| {
        command.heredocs > 0 || PRINTERS.contains(&file_name(command.program()))
    };
    let mut commands = started.typed().filter(is_printed);
    let file = commands.find_map(|command| redirect_targets(command).next())?;
    Some(named(MSG_PRINTED_INTO, &[(fill::FILE, file.into())]))
}

/// Why a command writes into the repository by a redirect.
pub(super) fn written_into(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    let file = started.typed().find_map(|command| {
        redirect_targets(command).find(|file| is_in_repository(file, command, lanes))
    })?;
    Some(named(MSG_WRITES_INTO, &[(fill::FILE, file.into())]))
}

fn is_in_repository(path: &str, command: &ShellCommand, lanes: &WorkLanes) -> bool {
    is_in_copy(&resolved(path, &command.folder), lanes.main())
}

/// Why a command edits a file of the repository in place.
pub(super) fn edited_in_place(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    let is_editing = |command: &ShellCommand| {
        let arguments = command.arguments();
        let mut options = arguments.iter().map(|word| letters_of(word));
        let is_file = |path: &str| resolved(path, &command.folder).is_file();
        let is_edited = |path: &&str| is_file(path) && is_in_repository(path, command, lanes);
        file_name(command.program()) == IN_PLACE_EDITOR
            && options.any(|letters| letters.contains(IN_PLACE_OPTION))
            && plain_arguments(arguments, &[]).iter().any(is_edited)
    };
    let is_refused = started.typed().any(is_editing);
    is_refused.then(|| MSG_EDITS_IN_PLACE.to_string())
}

/// The paths that a program that changes files changes, those left out whose start the hook cannot read; none for any
/// other program.
pub(super) fn changed_paths(command: &ShellCommand) -> Vec<&str> {
    let mut paths = typed_changed_paths(command);
    paths.retain(|path| !path.starts_with(UNREAD));
    paths
}

/// The paths that a program that changes files changes, as they are typed; none for any other program.
pub(super) fn typed_changed_paths(command: &ShellCommand) -> Vec<&str> {
    let mut paths = plain_arguments(command.arguments(), &[]);
    let program = file_name(command.program());
    if program == COPIER {
        paths = paths.pop().into_iter().collect();
    } else if !(MAKES_EACH.contains(&program) || MAKES_LAST.contains(&program))
        && program != REMOVER
    {
        paths.clear();
    }
    paths
}

/// The paths that a command makes, by a redirect or by a program that makes files or folders.
fn made_paths(command: &ShellCommand) -> Vec<&str> {
    let mut made = changed_paths(command);
    let program = file_name(command.program());
    if program == REMOVER {
        made.clear();
    } else if MAKES_LAST.contains(&program) {
        made = made.pop().into_iter().collect();
    }
    made.extend(redirect_targets(command));
    made
}

/// Why a command makes something in a scratch folder that is not in the list.
pub(super) fn unlisted_target(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    started.typed().find_map(|command| {
        made_paths(command)
            .into_iter()
            .find_map(|path| unlisted_path(path, &command.folder, lanes))
    })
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
