// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The files the check reads as they are on disk, committed or not: the hash git gives each one's content, and the one
//! it gives every file of the repository.

use std::fs;
use std::path::Path;
use std::process::{self, Command};

use super::plan::Plan;
use crate::constants::made_paths::RUN_FILES;
use crate::constants::shell_command::GIT;
use crate::constants::worktrees::ADD;
use crate::program_output::{git, output_of};
use crate::test_times::problem_at;
use crate::text::ERR_NO_CHECKED_FILE;

/// What git prints between a file's hash and its path.
const BEFORE_PATH: char = '\t';

pub(super) struct CheckedFiles {
    /// The hash of the tree that every file of the repository makes, those the check does not read included.
    pub(super) stamp: String,
    pub(super) files: Vec<CheckedFile>,
}

/// A file by its path from the top folder, with its mode and the hash of its content.
#[derive(PartialEq)]
pub(super) struct CheckedFile {
    pub(super) path: String,
    pub(super) content: String,
}

impl CheckedFiles {
    /// The files as they are now.
    pub(super) fn from_disk(plan: &Plan, top: &Path) -> Result<CheckedFiles, String> {
        let stamp = stamp_on_disk(top)?;
        let listed = git(
            top,
            &["-c", "core.quotePath=false", "ls-tree", "-r", &stamp],
        )?;
        let file = |line: &str| {
            let (content, path) = line.split_once(BEFORE_PATH)?;
            Some(CheckedFile {
                path: path.to_string(),
                content: content.to_string(),
            })
        };
        let checked = &plan.checked_files;
        let mut files: Vec<CheckedFile> = listed.lines().filter_map(file).collect();
        files.retain(|file| checked.iter().any(|folder| is_under(&file.path, folder)));
        Ok(CheckedFiles { stamp, files })
    }

    /// The files at or under a path; an error where there is none, since such a path names a file that was moved.
    pub(super) fn under(&self, path: &str) -> Result<Vec<&CheckedFile>, String> {
        let mut found: Vec<&CheckedFile> = self.files.iter().collect();
        found.retain(|file| is_under(&file.path, path));
        if found.is_empty() {
            return Err(format!("{ERR_NO_CHECKED_FILE}{path}"));
        }
        Ok(found)
    }

    /// Whether any of them was written after another file, which may be missing.
    pub(super) fn has_changed_since(&self, top: &Path, other: &Path) -> bool {
        let written = |path: &Path| fs::metadata(path).and_then(|file| file.modified()).ok();
        let other = written(other);
        let is_newer = |file: &CheckedFile| written(&top.join(&file.path)) > other;
        self.files.iter().any(is_newer)
    }

    /// The files directly in a folder.
    pub(super) fn directly_in(&self, folder: &str) -> Vec<&CheckedFile> {
        let is_in = |file: &&CheckedFile| Path::new(&file.path).parent() == Some(Path::new(folder));
        self.files.iter().filter(is_in).collect()
    }
}

/// Whether a path is a file or folder itself, or is in that folder.
pub(super) fn is_under(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The hash of the tree that the files on disk make, tracked or not but for those that git ignores, through an index of
/// its own, so that the repository's index does not change.
fn stamp_on_disk(top: &Path) -> Result<String, String> {
    let index = top
        .join(RUN_FILES)
        .join(format!("stamp_index_{}", process::id()));
    fs::create_dir_all(top.join(RUN_FILES)).map_err(problem_at(RUN_FILES))?;
    let with_index = |arguments: &[&str]| {
        let mut command = Command::new(GIT);
        command.args(arguments).current_dir(top);
        output_of(command.env("GIT_INDEX_FILE", &index))
    };
    let stamp = with_index(&[ADD, "--all"]).and_then(|_| with_index(&["write-tree"]));
    fs::remove_file(&index).map_err(problem_at(index.display()))?;
    stamp
}
