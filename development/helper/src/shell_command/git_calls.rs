// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Judges a call of git by its command.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::command_reader::ShellCommand;
use super::program_options::{split_options, value_of};
use super::{file_name, resolved};
use crate::constants::git_calls::{GIT_PATH, GIT_VALUE_OPTIONS, REBASE_FOLDERS, REFUSED_COMMANDS};
use crate::constants::shell_command::{FOLDER_OPTION, GIT};
use crate::constants::shell_text::UNREAD;
use crate::constants::worktrees::OPTIONS_END;
use crate::text::MSG_NOT_WRITTEN_OUT;
use crate::work_lanes::WorkLanes;

#[derive(Clone, Copy)]
pub(crate) enum RefusedWhen {
    Always,
    /// A rebase stopped at a conflict is finished by staging the files resolved by hand.
    OutsideRebase,
    GivenAFile,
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

    fn is_refused(&self, call: &GitCall<'_>) -> bool {
        call.name == self.name
            && match self.when {
                RefusedWhen::Always => true,
                RefusedWhen::OutsideRebase => !is_rebasing(&call.folder),
                RefusedWhen::GivenAFile => call.is_given_a_file(),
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

pub(crate) fn git_refusal(command: &ShellCommand, _: &WorkLanes) -> Option<String> {
    let call = GitCall::from_command(command)?;
    if call.name.contains(UNREAD) {
        return Some(MSG_NOT_WRITTEN_OUT.to_string());
    }
    let refused = REFUSED_COMMANDS
        .iter()
        .find(|refused| refused.is_refused(&call))?;
    Some(refused.refusal.to_string())
}
