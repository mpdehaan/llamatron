// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How development/made_paths.tsv is written, and the names the hook and the landing read it with.

/// How a line that says something of the list itself starts, what is between the parts of a line, and which of them are
/// its path and its kind.
pub(crate) const COMMENT: char = '#';
pub(crate) const BETWEEN_PARTS: char = '\t';
pub(crate) const PATH: usize = 1;
pub(crate) const KIND: usize = 3;
/// The kinds that the tools ask for: what a landing empties, the code of trials, and the worktrees with the locks and
/// what llamatron exported.
pub(crate) const TEMPORARY: &str = "temporary";
pub(crate) const TRIALS: &str = "trials";
pub(crate) const WORK: &str = "work";

/// The folder of the temporary files of the tools, and that of the copies of the code that try a change of it.
pub(crate) const RUN_FILES: &str = "scratch/run";
pub(crate) const THROWAWAY: &str = "scratch/throwaway";

/// The programs that make each file or folder they are given, those that make the last one, and the one that removes
/// each.
pub(crate) const MAKES_EACH: [&str; 2] = ["mkdir", "touch"];
pub(crate) const MAKES_LAST: [&str; 2] = ["cp", "mv"];
pub(crate) const REMOVER: &str = "rm";
