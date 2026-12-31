// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Judges a call of git by its command.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::command_reader::ShellCommand;
use super::program_options::{has_option, plain_arguments, split_options, value_of};
use super::throwaway_worktree::changes_throwaway;
use super::{file_name, resolved};
use crate::constants::git_calls::{
    ALIAS_START, GIT_PATH, GIT_VALUE_OPTIONS, REBASE_COMMANDS, REBASE_FOLDERS, REFUSED_COMMANDS,
};
use crate::constants::shell_command::{FOLDER_OPTION, GIT};
use crate::constants::shell_text::UNREAD;
use crate::constants::worktrees::{
    BRANCH_CHANGES, BRANCH_LISTS, BRANCH_VALUE_OPTIONS, OPTIONS_END,
};
use crate::text::MSG_NOT_WRITTEN_OUT;
use crate::work_lanes::WorkLanes;

#[derive(Clone, Copy)]
pub(crate) enum RefusedWhen {
    Always,
    /// A rebase stopped at a conflict is finished by staging the files resolved by hand.
    OutsideRebase,
    GivenAFile,
    ChangingBranches,
    /// `git fetch` moves a branch of this repository where it is given one after a colon.
    GivenAColon,
    OutsideThrowaway,
    /// A rebase commits by itself where it runs commands between its commits.
    RunningCommands,
}

pub(crate) struct RefusedGitCommand {
    name: &'static str,
    when: RefusedWhen,
    refusal: &'static str,
}

impl RefusedGitCommand {
    pub(crate) const fn new(name: &'static str, when: RefusedWhen, refusal: &'static str) -> Self {
        Self {
            name,
            when,
            refusal,
        }
    }

    fn is_refused(&self, call: &GitCall<'_>, lanes: &WorkLanes) -> bool {
        call.name == self.name
            && match self.when {
                RefusedWhen::Always => true,
                RefusedWhen::OutsideRebase => !is_rebasing(&call.folder),
                RefusedWhen::GivenAFile => call.is_given_a_file(),
                RefusedWhen::ChangingBranches => call.is_changing_branches(),
                RefusedWhen::GivenAColon => call.arguments.iter().any(|word| word.contains(':')),
                RefusedWhen::OutsideThrowaway => !changes_throwaway(call, lanes),
                RefusedWhen::RunningCommands => call.has_any_option(&REBASE_COMMANDS),
            }
    }
}

/// A call of git: the folder that it works in, its command, and the words after that.
pub(super) struct GitCall<'command> {
    pub(super) folder: PathBuf,
    pub(super) name: &'command str,
    pub(super) arguments: &'command [String],
}

impl<'command> GitCall<'command> {
    /// The call that a command is; none where it is another program's, or names no command of git's.
    pub(super) fn from_command(command: &'command ShellCommand) -> Option<GitCall<'command>> {
        if file_name(command.program()) != GIT {
            return None;
        }
        let (options, rest) = split_options(command.arguments(), &GIT_VALUE_OPTIONS);
        let (name, arguments) = rest.split_first()?;
        let given = value_of(options, FOLDER_OPTION);
        Some(GitCall {
            folder: resolved(given.unwrap_or_default(), &command.folder),
            name,
            arguments,
        })
    }

    fn is_given_a_file(&self) -> bool {
        self.arguments
            .iter()
            .any(|word| word == OPTIONS_END || resolved(word, &self.folder).exists())
    }

    /// `git branch` makes a branch where it is given a name and no option by which it lists.
    fn is_changing_branches(&self) -> bool {
        let is_named = !plain_arguments(self.arguments, &BRANCH_VALUE_OPTIONS).is_empty();
        self.has_any_option(&BRANCH_CHANGES) || (is_named && !self.has_any_option(&BRANCH_LISTS))
    }

    fn has_any_option(&self, options: &[&str]) -> bool {
        let has = |option: &&str| has_option(self.arguments, option);
        options.iter().any(has)
    }
}

/// Whether a rebase is stopped in the repository that a folder is in: its git folder, which for a worktree is one of its
/// own, contains one of the folders that a rebase leaves while it runs.
fn is_rebasing(folder: &Path) -> bool {
    REBASE_FOLDERS.iter().any(|name| {
        let asked = Command::new(GIT)
            .arg(FOLDER_OPTION)
            .arg(folder)
            .args(GIT_PATH)
            .arg(name)
            .output();
        let Ok(answer) = asked else {
            return false;
        };
        let path = String::from_utf8_lossy(&answer.stdout);
        answer.status.success() && resolved(path.trim(), folder).is_dir()
    })
}

pub(crate) fn git_refusal(command: &ShellCommand, lanes: &WorkLanes) -> Option<String> {
    let call = GitCall::from_command(command)?;
    let is_alias = |word: &String| word.to_lowercase().starts_with(ALIAS_START);
    if call.name.contains(UNREAD) || command.arguments().iter().any(is_alias) {
        return Some(MSG_NOT_WRITTEN_OUT.to_string());
    }
    let refused = REFUSED_COMMANDS
        .iter()
        .find(|refused| refused.is_refused(&call, lanes))?;
    Some(refused.refusal.to_string())
}
