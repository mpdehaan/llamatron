// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The change of folder the hook refuses while a lane is open: a `cd` to a folder outside the open lane's worktree.

use std::path::Path;

use super::{changed_folder, commands_in_folders, without_heredoc_bodies};
use crate::text::MSG_FOLDER_OUTSIDE_LANE;
use crate::work_lanes::WorkLanes;

/// Why a command run from a folder changes the session's folder to one outside the open lane's worktree; None where no
/// lane is open, or where every `cd` of it stays inside that worktree.
pub(super) fn left_open_lane(command: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    if !lanes.has_open() {
        return None;
    }
    let line = without_heredoc_bodies(command);
    let commands = commands_in_folders(&line, folder);
    let mut targets = commands
        .iter()
        .filter_map(|command| changed_folder(&command.words, &command.folder));
    targets
        .any(|target| !lanes.is_in_open_lane(&target))
        .then(|| MSG_FOLDER_OUTSIDE_LANE.to_string())
}
