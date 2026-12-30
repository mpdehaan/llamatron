// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words by which git is asked for the worktrees and the branches of the lanes, and what the hook reads a call of
//! git's for them by.

pub(crate) const WORKTREE: &str = "worktree";
pub(crate) const ADD: &str = "add";
/// The option that leaves out what git says while it works, so that only its error is said.
pub(crate) const QUIET: &str = "-q";
/// Each subcommand that makes, moves or removes a worktree, with how many of its first words that are no options name
/// the folders that it changes.
pub(crate) const PLACING: [(&str, usize); 3] = [(ADD, 1), ("move", 2), ("remove", 1)];
/// The option of `add` that makes a new branch, named by the word after it.
pub(crate) const NEW_BRANCH: &str = "-b";
/// The options of these subcommands that take a value: a new branch's name, and why a worktree is locked.
pub(crate) const PLACING_VALUE_OPTIONS: [&str; 3] = [NEW_BRANCH, "-B", "--reason"];

pub(crate) const BRANCH: &str = "branch";
pub(crate) const BRANCH_VALUE_OPTIONS: [&str; 2] = ["--format", "--sort"];
/// The options with which `git branch` changes a branch, and those with which it lists the branches that its other words
/// are about.
pub(crate) const BRANCH_CHANGES: [&str; 17] = [
    "-c",
    "-C",
    "-d",
    "-D",
    "-f",
    "-m",
    "-M",
    "-t",
    "-u",
    "--copy",
    "--delete",
    "--edit-description",
    "--force",
    "--move",
    "--set-upstream-to",
    "--track",
    "--unset-upstream",
];
pub(crate) const BRANCH_LISTS: [&str; 7] = [
    "-l",
    "--list",
    "--contains",
    "--no-contains",
    "--merged",
    "--no-merged",
    "--points-at",
];
/// The word after which no word is an option.
pub(crate) const OPTIONS_END: &str = "--";
/// The name of the one lane that a worktree is made for.
pub(crate) const LANE: &str = "lane";
/// The branch a lane's new branch starts from.
pub(crate) const MAIN_BRANCH: &str = "main";
/// git's question whether a branch is there, and the start of a branch's full name.
pub(crate) const BRANCH_IS_THERE: [&str; 3] = ["rev-parse", "--verify", "--quiet"];
pub(crate) const BRANCHES: &str = "refs/heads/";
pub(crate) const MOVE_FORWARD: [&str; 2] = ["merge", "--ff-only"];
/// The files of a copy of the repository, at or under the paths after these words, that are not committed.
pub(crate) const FILES_NOT_COMMITTED: [&str; 3] = ["status", "--porcelain", "--"];
/// How many commits main has that the branch checked out has not, and how many that branch has that main has not.
pub(crate) const COUNT_COMMITS_APART: [&str; 4] =
    ["rev-list", "--left-right", "--count", "main...HEAD"];
