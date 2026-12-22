// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the working tree changes in the source since the last commit, as git tells it: the lines added to each file,
//! and the places lines were taken from.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use crate::rename_only::is_rename_only;
use crate::rust_names;

/// The last commit, as git names it.
pub(crate) const LAST_COMMIT: &str = "HEAD";
/// The git commands a change is read by: its diff from the last commit with no lines of context, and the files git does
/// not track yet, leaving out what it ignores; and how a diff marks a file, its hunks and its added lines.
const DIFF_ARGUMENTS: [&str; 6] = [
    rust_names::DIFF,
    LAST_COMMIT,
    "-U0",
    "--",
    rust_names::SRC,
    rust_names::DEVELOPMENT,
];
const UNTRACKED_ARGUMENTS: [&str; 6] = [
    "ls-files",
    "--others",
    "--exclude-standard",
    "--",
    rust_names::SRC,
    rust_names::DEVELOPMENT,
];
const ADDED_FILE: &str = "+++ b/";
const OTHER_FILE: &str = "+++ ";
const HUNK: &str = "@@";
const HUNK_START: char = '+';
const ADDED_LINE: &str = "+";
const REMOVED_LINE: &str = "-";
/// How a diff starts each file it holds.
const FILE_HEADER: &str = "diff ";
/// The comma between a hunk's first line and its count of lines, such as +12,3.
const HUNK_COUNT_SEPARATOR: char = ',';
/// What is said of a git command that fails, after the command.
const GIT_FAILED: &str = "ended with an error";
/// What stands between a command's arguments.
const ARGUMENTS_JOIN: &str = " ";

/// The lines a change adds to a file, and the lines it takes others from below, both as the file now counts them.
#[derive(Default)]
pub(crate) struct ChangedLines {
    added: BTreeSet<usize>,
    removed_below: BTreeSet<usize>,
}

impl ChangedLines {
    pub(crate) fn is_added(&self, line: usize) -> bool {
        self.added.contains(&line)
    }

    /// Whether the change adds a line to an item standing from one line to another, or takes one from inside it.
    pub(crate) fn touches(&self, first: usize, last: usize) -> bool {
        let has_added = self.added.range(first..=last).next().is_some();
        has_added || self.removed_below.range(first..last).next().is_some()
    }

    fn add(&mut self, hunk: &Hunk) {
        if hunk.added.is_empty() {
            self.removed_below.insert(hunk.start);
        } else {
            self.added.extend(hunk.start..hunk.start + hunk.added.len());
        }
    }
}

/// The changed lines of each file by its path, None for a file git does not track yet, which is read whole.
pub(crate) type ChangedFiles = BTreeMap<String, Option<ChangedLines>>;

/// One hunk of a change's diff: the file it changes, the line its added lines start on, or the line its removed lines
/// stood below where it adds none, and the lines it removes and adds.
struct Hunk {
    path: String,
    start: usize,
    removed: Vec<String>,
    added: Vec<String>,
}

/// Open a hunk from its header in the file being read, and say whether one was opened: a file the change removes has
/// no lines to read.
fn open_hunk(hunks: &mut Vec<Hunk>, path: Option<&String>, header: &str) -> bool {
    let Some(path) = path else {
        return false;
    };
    hunks.push(Hunk {
        path: path.clone(),
        start: hunk_start(header),
        removed: Vec::new(),
        added: Vec::new(),
    });
    true
}

/// Put a line of a diff's hunk among the lines the hunk adds or removes.
fn push_hunk_line(hunks: &mut [Hunk], line: &str) {
    let Some(hunk) = hunks.last_mut() else {
        return;
    };
    if let Some(added) = line.strip_prefix(ADDED_LINE) {
        hunk.added.push(added.to_string());
    } else if let Some(removed) = line.strip_prefix(REMOVED_LINE) {
        hunk.removed.push(removed.to_string());
    }
}

/// The hunks of a diff.
fn hunks_of(diff: &str) -> Vec<Hunk> {
    let mut hunks = Vec::new();
    let mut path = None::<String>;
    let mut in_hunk = false;
    for line in diff.lines() {
        if line.starts_with(FILE_HEADER) {
            in_hunk = false;
        } else if line.starts_with(HUNK) {
            in_hunk = open_hunk(&mut hunks, path.as_ref(), line);
        } else if in_hunk {
            push_hunk_line(&mut hunks, line);
        } else if let Some(file) = line.strip_prefix(ADDED_FILE) {
            path = Some(file.to_string());
        } else if line.starts_with(OTHER_FILE) {
            path = None;
        }
    }
    hunks
}

/// The first line a hunk adds, from its header, such as the 12 of `@@ -10,2 +12,3 @@`.
fn hunk_start(header: &str) -> usize {
    let start = header
        .split(' ')
        .find_map(|part| part.strip_prefix(HUNK_START));
    let first = start.and_then(|start| start.split(HUNK_COUNT_SEPARATOR).next());
    first.and_then(|first| first.parse().ok()).unwrap_or(0)
}

/// The lines the hunks chosen change, by file.
fn lines_changed_by(hunks: &[Hunk], chooses: fn(&Hunk) -> bool) -> ChangedFiles {
    let mut files = ChangedFiles::new();
    for hunk in hunks.iter().filter(|hunk| chooses(hunk)) {
        let lines = files.entry(hunk.path.clone()).or_default();
        lines.get_or_insert_with(ChangedLines::default).add(hunk);
    }
    files
}

/// The lines of the source that the hunks chosen change, by file, and every file git does not track yet, or why git
/// could not tell.
fn read_changed_lines(chooses: fn(&Hunk) -> bool) -> Result<ChangedFiles, String> {
    let mut files = lines_changed_by(&hunks_of(&git(&DIFF_ARGUMENTS)?), chooses);
    let untracked = git(&UNTRACKED_ARGUMENTS)?;
    files.extend(untracked.lines().map(|file| (file.to_string(), None)));
    Ok(files)
}

/// The lines of the source the working tree changes since the last commit.
pub(crate) fn changed_lines() -> Result<ChangedFiles, String> {
    read_changed_lines(|_| true)
}

/// The lines that change what a function is: those of every hunk but the ones that only rename or move a line break,
/// which leave a function as it was (.claude/core/CODE.md, "The code").
pub(crate) fn touched_lines() -> Result<ChangedFiles, String> {
    read_changed_lines(|hunk| !is_rename_only(&hunk.removed, &hunk.added))
}

/// What a git command prints, or why it failed.
pub(crate) fn git(arguments: &[&str]) -> Result<String, String> {
    let said = |problem: &str| {
        let command = arguments.join(ARGUMENTS_JOIN);
        format!("{} {command} {GIT_FAILED}: {problem}", rust_names::GIT)
    };
    let output = Command::new(rust_names::GIT)
        .args(arguments)
        .output()
        .map_err(|problem| said(&problem.to_string()))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(said(String::from_utf8_lossy(&output.stderr).trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A change that takes two lines from below line 9 of a file, and adds one as its line 20.
    const DIFF: &str = "diff --git a/src/one.rs b/src/one.rs\n--- a/src/one.rs\n+++ b/src/one.rs\n\
        @@ -10,2 +9,0 @@ fn f\n-    let a = 1;\n-    b(a);\n@@ -21,0 +20 @@ fn g\n+    c();\n";
    const CHANGED: &str = "src/one.rs";

    #[test]
    fn a_function_that_only_loses_lines_is_touched_and_its_neighbors_are_not() {
        let files = lines_changed_by(&hunks_of(DIFF), |_| true);
        let lines = files[CHANGED].as_ref().unwrap();
        let [around, before, after, adding] = [(8, 12), (5, 9), (10, 14), (18, 22)];
        assert!(lines.touches(around.0, around.1));
        assert!(!lines.touches(before.0, before.1));
        assert!(!lines.touches(after.0, after.1));
        assert!(lines.touches(adding.0, adding.1));
        let (added, below_removed) = (20, 9);
        assert!(lines.is_added(added) && !lines.is_added(below_removed));
    }

    #[test]
    fn a_git_command_that_fails_is_an_error_and_not_an_empty_change() {
        assert!(git(&["no-such-command"]).is_err());
        assert!(git(&["rev-parse", LAST_COMMIT]).is_ok());
    }
}
