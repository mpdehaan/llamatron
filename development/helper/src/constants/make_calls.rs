// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The makefiles' targets that the hook treats in a way of their own, and the words by which it reads a call of make.

pub(crate) const MAKE: &str = "make";
pub(crate) const MAKEFILE: &str = "Makefile";
pub(crate) const MAKEFILES: [&str; 2] = [MAKEFILE, "Makefile.dev"];
pub(crate) const FILE_OPTION: &str = "-f";
/// The options that change neither what the targets do nor where.
pub(crate) const PLAIN_OPTIONS: [&str; 5] = ["-s", "--silent", "-k", "-j", "--no-print-directory"];
/// The options with which make runs no target.
pub(crate) const PRINT_OPTIONS: [&str; 3] = ["-n", "--dry-run", "--help"];
/// The variables that the targets take. Any other would change what a target runs, such as the program that it builds
/// with.
pub(crate) const TARGET_VARIABLES: [&str; 8] = [
    "ARGUMENTS",
    FILES_VARIABLE,
    "LIBRARY",
    "OPTIONS",
    "RECORD",
    "SET",
    "SETS",
    "TRIAL",
];
/// The marks in a variable's value that a target's shell would read as another command or as something to put in their
/// place.
pub(crate) const SHELL_MARKS: [char; 10] = [';', '&', '|', '`', '$', '<', '>', '(', ')', '\n'];

/// The program that sets variables for the one that it starts.
pub(crate) const ENVIRONMENT: &str = "env";

pub(crate) const COMMIT_TARGET: &str = "commit";
pub(crate) const FILES_VARIABLE: &str = "FILES";
/// The marks that no file's path in a commit has, since the target's shell puts files in their place.
pub(crate) const FILE_PATTERNS: [char; 5] = ['*', '?', '[', '{', '~'];

/// The targets whose failure no other command may hide, besides the two of the check, whose output goes into no pipe
/// either.
pub(crate) const ALONE_TARGETS: [&str; 3] = ["build", PUSH_TARGET, "unused-code-scan"];
pub(crate) const CHECK_TARGETS: [&str; 2] = ["check", "check-changes"];

/// How the names of the targets start that build, test, check, compare or land, which a lane that is not open may not
/// run.
pub(crate) const LANE_WORK: [&str; 14] = [
    "build",
    "run",
    "demos",
    "test",
    "check",
    "land",
    "compare",
    "record-",
    "measure-window",
    "show-set-levels",
    "show-headroom",
    "show-picture",
    "show-step",
    "unused-code-scan",
];
pub(crate) const PUSH_TARGET: &str = "push";
