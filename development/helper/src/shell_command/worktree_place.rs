// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The worktree the hook refuses to place: one that `git worktree add` or `git worktree move` puts in a folder outside
//! the main checkout's scratch/worktrees/.

use std::iter::once;
use std::path::Path;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::{
    command_folder, commands_in_folders, file_name, option_count, program_and_arguments, resolved,
    without_heredoc_bodies,
};
use crate::constants::shell_command::{GIT, OPTION_START};
use crate::constants::worktrees::{
    GIT_VALUE_OPTIONS, OPTIONS_END, PLACING, PLACING_VALUE_OPTIONS, WORKTREE,
};
use crate::text::MSG_WORKTREE_OUTSIDE;
use crate::work_lanes::WorkLanes;

/// Why a command run from a folder places a worktree outside the main checkout's scratch/worktrees/; None where none
/// of its commands places one, or each places it in a folder inside them.
pub(super) fn misplaced_worktree(
    command: &str,
    folder: &Path,
    lanes: &WorkLanes,
) -> Option<String> {
    let line = without_heredoc_bodies(command);
    let commands = commands_in_folders(&line, folder);
    let outside = commands.iter().find_map(|command| {
        let place = worktree_place(&command.words)?;
        let found = resolved(place, &command_folder(&command.words, &command.folder));
        lanes.lane_of(&found).is_none().then(|| place.to_string())
    })?;
    Some(named(MSG_WORKTREE_OUTSIDE, &[(fill::PATH, outside.into())]))
}

/// The folder, as typed, that one command's words place a worktree in: the path of `git worktree add`, the new path of
/// `git worktree move`; None for any other command.
fn worktree_place(words: &[String]) -> Option<&str> {
    let (program, arguments) = program_and_arguments(words)?;
    if file_name(program) != GIT {
        return None;
    }
    let command = &arguments[option_count(arguments, &GIT_VALUE_OPTIONS)..];
    let [worktree, subcommand, rest @ ..] = command else {
        return None;
    };
    if worktree != WORKTREE {
        return None;
    }
    let (_, at) = PLACING.iter().find(|(name, _)| subcommand == name)?;
    plain_words(rest).get(*at).copied()
}

/// The words of a subcommand's arguments that are no options, each option that takes a value left out with it, and
/// every word after `--`.
fn plain_words(arguments: &[String]) -> Vec<&str> {
    match arguments {
        [end, rest @ ..] if end == OPTIONS_END => rest.iter().map(String::as_str).collect(),
        [option, _, rest @ ..] if PLACING_VALUE_OPTIONS.contains(&option.as_str()) => {
            plain_words(rest)
        }
        [option, rest @ ..] if option.starts_with(OPTION_START) => plain_words(rest),
        [word, rest @ ..] => once(word.as_str()).chain(plain_words(rest)).collect(),
        [] => Vec::new(),
    }
}
