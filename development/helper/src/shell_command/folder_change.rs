// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuses a `cd` that moves the session's folder out of the open lane's worktree.

use super::command_reader::{ShellCommand, StartedCommands};
use super::resolved;
use crate::constants::shell_text::{CHANGE_FOLDER, HOME_START};
use crate::text::MSG_FOLDER_OUTSIDE_LANE;
use crate::work_lanes::WorkLanes;

pub(super) fn left_open_lane(started: &StartedCommands, lanes: &WorkLanes) -> Option<String> {
    if !lanes.has_open() {
        return None;
    }
    // A `cd` in a substitution, or in a line handed to a shell, moves only the shell of that group.
    let is_change =
        |command: &&ShellCommand| command.group == 0 && command.program() == CHANGE_FOLDER;
    let mut changes = started.commands.iter().filter(is_change);
    let is_outside = |change: &ShellCommand| {
        let target = change
            .arguments()
            .first()
            .map_or(HOME_START, String::as_str);
        !lanes.is_in_open_lane(&resolved(target, &change.folder))
    };
    changes
        .any(is_outside)
        .then(|| MSG_FOLDER_OUTSIDE_LANE.to_string())
}
