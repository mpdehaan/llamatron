// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tells the calls of git that make, move or remove a throwaway worktree, in the scratch folder of a lane's worktree,
//! which no command of the tool does.

use std::path::Path;

use super::git_calls::GitCall;
use super::program_options::plain_arguments;
use super::resolved;
use crate::constants::made_paths::THROWAWAY;
use crate::constants::worktrees::{PLACING, PLACING_VALUE_OPTIONS};
use crate::work_lanes::WorkLanes;

pub(super) fn changes_throwaway(call: &GitCall<'_>, lanes: &WorkLanes) -> bool {
    let Some((subcommand, rest)) = call.arguments.split_first() else {
        return false;
    };
    let placing = PLACING.iter().find(|(name, _)| subcommand == name);
    let folders = plain_arguments(rest, &PLACING_VALUE_OPTIONS);
    let is_throwaway = |folder: &&str| is_throwaway(&resolved(folder, &call.folder), lanes);
    placing
        .and_then(|(_, count)| folders.get(..*count))
        .is_some_and(|changed| changed.iter().all(is_throwaway))
}

fn is_throwaway(folder: &Path, lanes: &WorkLanes) -> bool {
    let throwaway = lanes.copy_of(folder).join(THROWAWAY);
    lanes.lane_of(folder).is_some() && folder != throwaway && folder.starts_with(&throwaway)
}
