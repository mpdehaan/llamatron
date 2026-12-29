// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The name of the designs folder, and git's commands that commit, push and pull it.

/// The designs folder's name, beside the main checkout, and the folder in it that git stores its repository in.
pub(crate) const DESIGNS: &str = "llamatron_designs";
pub(crate) const GIT_FOLDER: &str = ".git";
/// git's options before each command: a path is read as it is typed, never as a pattern, and neither git nor the
/// program it connects with asks for a password on the terminal.
pub(crate) const NO_PATTERNS_NO_QUESTIONS: [&str; 5] = [
    "--literal-pathspecs",
    "-c",
    "core.sshCommand=ssh -o BatchMode=yes",
    "-c",
    "credential.interactive=false",
];
/// git's question which repository it works on.
pub(crate) const REPOSITORY: [&str; 2] = ["rev-parse", "--absolute-git-dir"];
/// git's list of the files it has that a path names, in the index or in the last commit, each ending in a mark.
pub(crate) const LIST_FILES: [&str; 5] = [
    "ls-files",
    "-z",
    "--error-unmatch",
    "--with-tree=HEAD",
    "--",
];
pub(crate) const LIST_MARK: char = '\0';
/// git's commands that commit the files named after them, new ones first added to its index.
pub(crate) const ADD_FILES: [&str; 2] = ["add", "--"];
pub(crate) const COMMIT_WITH: [&str; 2] = ["commit", "-m"];
/// git's questions which branch is checked out, and which remote and which of its branches a branch follows.
pub(crate) const BRANCH: [&str; 2] = ["symbolic-ref", "HEAD"];
pub(crate) const FOLLOWED: [&str; 2] = [
    "for-each-ref",
    "--format=%(upstream:remotename) %(upstream:remoteref)",
];
/// git's command that shows the last commit on a line.
pub(crate) const LAST_COMMIT: [&str; 3] = ["show", "--no-patch", "--oneline"];
/// git's command that pushes, what is pushed before the branch it goes to, and what git says where the remote has
/// commits that the pushed branch does not have.
pub(crate) const PUSH: &str = "push";
pub(crate) const FROM_LAST_COMMIT: &str = "HEAD:";
pub(crate) const REJECTED: &str = "[rejected]";
/// git's command that merges a remote's branch, whatever git's settings say of how to pull.
pub(crate) const PULL: [&str; 6] = [
    "pull",
    "--quiet",
    "--no-rebase",
    "--ff",
    "--no-edit",
    "--no-autostash",
];
/// git's question whether a merge is not finished, its list of the files in conflict, and its command that puts back
/// what was there before the merge.
pub(crate) const MERGE_UNFINISHED: [&str; 4] = ["rev-parse", "--quiet", "--verify", "MERGE_HEAD"];
pub(crate) const FILES_IN_CONFLICT: [&str; 3] = ["diff", "--name-only", "--diff-filter=U"];
pub(crate) const UNDO_MERGE: [&str; 2] = ["merge", "--abort"];
