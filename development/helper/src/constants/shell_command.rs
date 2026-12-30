// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of what Claude Code hands a hook and reads back from it, the folders and files of the scratch folder that
//! the hook knows, and the words by which it finds what a command writes.

pub(crate) const SHELL: &str = "sh";
pub(crate) const GIT: &str = "git";
/// The option of git, of make and of the project's tools that names the folder they work in.
pub(crate) const FOLDER_OPTION: &str = "-C";

/// The folder under the top folder, ignored by git, where the project's tools and Claude write their temporary files.
pub(crate) const SCRATCH: &str = "scratch";
/// The scratch folder's folder of worktrees: each is a copy of the repository with a scratch folder of its own.
pub(crate) const WORKTREES: &str = "worktrees";
/// The scratch folder's folder of saved scripts.
pub(crate) const SCRIPTS: &str = "scripts";
/// The file in the main checkout's scratch folder that names the open lane.
pub(crate) const OPEN_LANE_FILE: &str = "open_lane";

/// The shell's words that print what they are given.
pub(crate) const PRINTERS: [&str; 3] = ["echo", "printf", "print"];
/// The targets of a redirect that are no file.
pub(crate) const NOT_FILES: [&str; 3] = ["/dev/null", "/dev/stdout", "/dev/stderr"];
/// The editor that changes a file in place, and the letter of its option that does so.
pub(crate) const IN_PLACE_EDITOR: &str = "sed";
pub(crate) const IN_PLACE_OPTION: char = 'i';

pub(crate) const TOOL_INPUT: &str = "tool_input";
pub(crate) const COMMAND: &str = "command";
pub(crate) const WRITTEN_FILE: &str = "file_path";
pub(crate) const FOLDER: &str = "cwd";
pub(crate) const OUTPUT: &str = "hookSpecificOutput";
pub(crate) const EVENT: &str = "hookEventName";
pub(crate) const PRE_TOOL_USE: &str = "PreToolUse";
pub(crate) const DECISION: &str = "permissionDecision";
pub(crate) const REASON: &str = "permissionDecisionReason";
pub(crate) const DENY: &str = "deny";
/// The keys of what Claude Code hands a Stop hook and of its answer that starts the turn again.
pub(crate) const REFUSED_ALREADY: &str = "stop_hook_active";
pub(crate) const STOP_DECISION: &str = "decision";
pub(crate) const STOP_REASON: &str = "reason";
pub(crate) const BLOCK: &str = "block";
