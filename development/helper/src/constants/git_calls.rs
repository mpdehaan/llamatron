// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The commands of git that the hook refuses, and the words by which it reads a call of git.

use crate::constants::shell_command::FOLDER_OPTION;
use crate::constants::worktrees::{BRANCH, WORKTREE};
use crate::shell_command::git_calls::{RefusedGitCommand, RefusedWhen};
use crate::text::{
    MSG_GIT_ADD, MSG_GIT_BRANCH, MSG_GIT_PUSH, MSG_GIT_RESET, MSG_GIT_RM, MSG_GIT_STASH,
    MSG_GIT_UNCHECKED, MSG_GIT_UNDO, MSG_GIT_WORKTREE,
};

/// `commit` is not among them: `commit_form` judges it with the whole line that it is on.
pub(crate) const REFUSED_COMMANDS: [RefusedGitCommand; 18] = [
    RefusedGitCommand::new("add", RefusedWhen::OutsideRebase, MSG_GIT_ADD),
    RefusedGitCommand::new(BRANCH, RefusedWhen::ChangingBranches, MSG_GIT_BRANCH),
    RefusedGitCommand::new(WORKTREE, RefusedWhen::OutsideThrowaway, MSG_GIT_WORKTREE),
    RefusedGitCommand::new("push", RefusedWhen::Always, MSG_GIT_PUSH),
    RefusedGitCommand::new("rm", RefusedWhen::Always, MSG_GIT_RM),
    RefusedGitCommand::new("reset", RefusedWhen::Always, MSG_GIT_RESET),
    RefusedGitCommand::new("stash", RefusedWhen::Always, MSG_GIT_STASH),
    RefusedGitCommand::new("restore", RefusedWhen::Always, MSG_GIT_UNDO),
    RefusedGitCommand::new("checkout", RefusedWhen::GivenAFile, MSG_GIT_UNDO),
    RefusedGitCommand::new("merge", RefusedWhen::Always, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("pull", RefusedWhen::Always, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("cherry-pick", RefusedWhen::Always, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("revert", RefusedWhen::Always, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("am", RefusedWhen::Always, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("commit-tree", RefusedWhen::Always, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("update-ref", RefusedWhen::Always, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("fetch", RefusedWhen::GivenAColon, MSG_GIT_UNCHECKED),
    RefusedGitCommand::new("rebase", RefusedWhen::RunningCommands, MSG_GIT_UNCHECKED),
];
/// The options with which a rebase runs commands or stops for them between its commits.
pub(crate) const REBASE_COMMANDS: [&str; 4] = ["-x", "--exec", "-i", "--interactive"];
/// How the setting starts that gives a command of git's another name, under which the hook would not know it.
pub(crate) const ALIAS_START: &str = "alias.";
/// git's options before its command that take the word after them as their value.
pub(crate) const GIT_VALUE_OPTIONS: [&str; 7] = [
    FOLDER_OPTION,
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--config-env",
    "--attr-source",
];
/// git's question where a path is in a repository's git folder, and the folders that a rebase leaves there while it is
/// stopped.
pub(crate) const GIT_PATH: [&str; 2] = ["rev-parse", "--git-path"];
pub(crate) const REBASE_FOLDERS: [&str; 2] = ["rebase-merge", "rebase-apply"];

pub(crate) const COMMIT: &str = "commit";
/// What a commit of rule files alone has between `git commit` and the paths of its files: its message comes from
/// standard input.
pub(crate) const RULE_COMMIT_OPTIONS: [&str; 3] = ["-F", "-", "--"];
/// The rule files that are committed without the check: this one, and every file of the folder but those that change in
/// the commits of the scripts and the keys that they describe. The test plan is a rule file too, but it says what the
/// check does, so it is committed as code is.
pub(crate) const RULE_FILE: &str = "CLAUDE.md";
pub(crate) const RULE_FOLDER: &str = ".claude/";
pub(crate) const NOT_RULE_FILES: [&str; 2] = [
    ".claude/reference/COMMANDS.md",
    ".claude/reference/KEYMAP.md",
];
