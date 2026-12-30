// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuses a call of git that puts a worktree outside the main checkout's scratch/worktrees/, or in them under another
//! name than the one lane's.

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::command_reader::StartedCommands;
use super::git_calls::GitCall;
use super::program_options::plain_arguments;
use super::resolved;
use crate::constants::worktrees::{LANE, PLACING, PLACING_VALUE_OPTIONS, WORKTREE};
use crate::text::{MSG_WORKTREE_OTHER_NAME, MSG_WORKTREE_OUTSIDE};
use crate::work_lanes::WorkLanes;

pub(super) fn misplaced_worktree(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    let mut calls = started.commands.iter().filter_map(GitCall::from_command);
    calls.find_map(|call| {
        let place = worktree_place(&call)?;
        let found = resolved(place, &call.folder);
        let message = match lanes.lane_of(&found) {
            None => MSG_WORKTREE_OUTSIDE,
            Some(lane) if lane != LANE && found == lanes.copy_of(&found) => MSG_WORKTREE_OTHER_NAME,
            Some(_) => return None,
        };
        Some(named(message, &[(fill::PATH, place.into())]))
    })
}

/// The folder, as typed, that a call puts a worktree in.
fn worktree_place<'command>(call: &GitCall<'command>) -> Option<&'command str> {
    let (subcommand, rest) = call.arguments.split_first()?;
    if call.name != WORKTREE {
        return None;
    }
    let (_, at) = PLACING.iter().find(|(name, _)| subcommand == name)?;
    plain_arguments(rest, &PLACING_VALUE_OPTIONS)
        .get(*at)
        .copied()
}
