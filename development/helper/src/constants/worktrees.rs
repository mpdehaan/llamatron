// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words of git's worktree commands: the one that makes a lane's worktree, those that place a worktree in a
//! folder, and the options that take a value.

use crate::constants::shell_command::FOLDER_OPTION;

/// git's command for worktrees, and its subcommand that makes one.
pub(crate) const WORKTREE: &str = "worktree";
pub(crate) const ADD: &str = "add";
/// The option that leaves out what git says while it works, so that only its error is said.
pub(crate) const QUIET: &str = "-q";
/// Each subcommand that places a worktree in a folder, with which of its words that are no options names that
/// folder: the path of `add`, the new path of `move`.
pub(crate) const PLACING: [(&str, usize); 2] = [(ADD, 0), ("move", 1)];
/// git's options before its command that take a value: the folder it works in, and a setting.
pub(crate) const GIT_VALUE_OPTIONS: [&str; 2] = [FOLDER_OPTION, "-c"];
/// The option of `add` that makes a new branch, named by the word after it.
pub(crate) const NEW_BRANCH: &str = "-b";
/// The options of the placing subcommands that take a value: a new branch's name, and why a worktree is locked.
pub(crate) const PLACING_VALUE_OPTIONS: [&str; 3] = [NEW_BRANCH, "-B", "--reason"];
/// The word after which no word is an option.
pub(crate) const OPTIONS_END: &str = "--";
/// The branch a lane's new branch starts from.
pub(crate) const MAIN_BRANCH: &str = "main";
/// git's question whether a branch is there, and the start of a branch's full name.
pub(crate) const BRANCH_IS_THERE: [&str; 3] = ["rev-parse", "--verify", "--quiet"];
pub(crate) const BRANCHES: &str = "refs/heads/";
/// git's record of where main was: each commit with when main came to it, as the test times write a moment.
pub(crate) const MOVES_OF_MAIN: [&str; 5] = [
    "log",
    "-g",
    "--format=%H %gd",
    "--date=format-local:%Y-%m-%d %H:%M:%S",
    MAIN_BRANCH,
];
