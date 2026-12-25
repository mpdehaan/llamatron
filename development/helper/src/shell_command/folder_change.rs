// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The change of folder the hook refuses while a lane is open: a `cd` to a folder outside every open lane's worktree.

use std::path::Path;

use super::{changed_folder, commands_in_folders, without_heredoc_bodies};
use crate::open_lanes::WorkLanes;
use crate::text::MSG_FOLDER_OUTSIDE_LANES;

/// Why a command run from a folder changes the session's folder to one outside every open lane's worktree while a lane
/// is open; None where no lane is open, or where every `cd` of it stays inside an open lane's worktree.
pub(super) fn left_lanes(command: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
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
        .then(|| MSG_FOLDER_OUTSIDE_LANES.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_lanes::testing::{test_lanes, LANES};
    use crate::workspace::PROGRAM_SOURCE;

    /// The folder of a worktree the tool that starts a run makes for it, in the main checkout's `.claude/worktrees/`.
    const TOOL_WORKTREE: &str = ".claude/worktrees/agent-run";

    /// The hook's answer to a `cd` to a folder, run from the main checkout.
    fn answer(lanes: &WorkLanes, target: &Path) -> Option<String> {
        left_lanes(&format!("cd {}", target.display()), lanes.main(), lanes)
    }

    fn refused() -> Option<String> {
        Some(MSG_FOLDER_OUTSIDE_LANES.to_string())
    }

    #[test]
    fn a_cd_anywhere_passes_while_no_lane_is_open() {
        let lanes = test_lanes("folder-change-none-open");
        let [lane, ..] = LANES;
        assert_eq!(answer(&lanes, lanes.main()), None);
        assert_eq!(answer(&lanes, &lanes.worktree(lane)), None);
    }

    #[test]
    fn a_cd_into_an_open_lanes_worktree_or_a_folder_inside_it_passes() {
        let lanes = test_lanes("folder-change-into-open");
        let [open, ..] = LANES;
        lanes.open(open).expect("the lane opens");
        let worktree = lanes.worktree(open);
        assert_eq!(answer(&lanes, &worktree), None);
        assert_eq!(answer(&lanes, &worktree.join(PROGRAM_SOURCE)), None);
        let inside = format!("cd {} && cd {PROGRAM_SOURCE}", worktree.display());
        assert_eq!(left_lanes(&inside, lanes.main(), &lanes), None);
    }

    #[test]
    fn a_cd_out_of_every_open_lanes_worktree_while_a_lane_is_open_is_refused() {
        let lanes = test_lanes("folder-change-out-of-open");
        let [open, closed, ..] = LANES;
        lanes.open(open).expect("the lane opens");
        let worktree = lanes.worktree(open);
        assert_eq!(answer(&lanes, lanes.main()), refused());
        assert_eq!(answer(&lanes, &lanes.worktree(closed)), refused());
        assert_eq!(answer(&lanes, &lanes.main().join(TOOL_WORKTREE)), refused());
        let home = "cd";
        assert_eq!(left_lanes(home, &worktree, &lanes), refused());
        let after_another = format!("git status; cd {}", lanes.main().display());
        assert_eq!(left_lanes(&after_another, &worktree, &lanes), refused());
        let out_and_back = format!("cd .. && cd {}", worktree.display());
        assert_eq!(left_lanes(&out_and_back, &worktree, &lanes), refused());
    }
}
