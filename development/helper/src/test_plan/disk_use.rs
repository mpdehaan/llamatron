// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a landing asks and says of the disk: that the tools and Claude did not make too much before it starts, and what
//! is left once it has ended.

use std::cmp::Reverse;
use std::path::{Path, PathBuf};

use llamatron_strings::text::messages::MSG_LIST_JOIN;

use crate::constants::made_paths::{TRIALS, WORK};
use crate::constants::shell_command::SCRATCH;
use crate::folder_sizes::{gigabytes, sizes, whole_size, GIGABYTE};
use crate::made_paths::{is_listed, paths_where};
use crate::records::file_names;
use crate::text::{ERR_LAND_TOO_LARGE, MSG_LAND_FOLDER_SIZE, MSG_LAND_TRIALS_LEFT};

/// The most gigabytes with which a landing starts, twice what everything built once takes, and how many of the largest
/// things a refusal names.
const MOST_GIGABYTES: u64 = 28;
const LARGEST_NAMED: usize = 10;

/// Refuse a landing where what was made in the main checkout and in the worktree of the branch takes too much, naming
/// the largest things.
pub(super) fn refuse_too_large(main: &Path, worktree: &Path) -> Result<(), String> {
    let made = [main, worktree].map(made_in).concat();
    let mut sizes = sizes(&made)?;
    let whole = sizes.iter().map(|(_, bytes)| bytes).sum();
    let most = MOST_GIGABYTES * GIGABYTE;
    if whole <= most {
        return Ok(());
    }
    sizes.sort_by_key(|(_, bytes)| Reverse(*bytes));
    let largest = sizes.iter().take(LARGEST_NAMED);
    let lines = largest.map(|(path, bytes)| format!("\n{} {}", gigabytes(*bytes), path.display()));
    let (whole, most) = (gigabytes(whole), gigabytes(most));
    let named: String = lines.collect();
    Err(format!("{ERR_LAND_TOO_LARGE}{whole} > {most}{named}"))
}

/// The paths of what the tools and Claude made in a copy of the repository: those of the list but the worktrees, the
/// locks and what llamatron exported, and everything directly in its scratch folder that is not in the list.
fn made_in(copy: &Path) -> Vec<PathBuf> {
    let listed = paths_where(|kind| kind != WORK);
    let mut made: Vec<PathBuf> = listed.iter().map(|path| copy.join(path)).collect();
    for name in file_names(&copy.join(SCRATCH)) {
        let path = Path::new(SCRATCH).join(name);
        if !is_listed(&path) {
            made.push(copy.join(path));
        }
    }
    made
}

/// Say which code of trials is left in the worktree of a branch that landed, and how much the whole folder of the
/// repository takes.
pub(super) fn say_what_is_left(main: &Path, worktree: &Path) -> Result<(), String> {
    for trials in paths_where(|kind| kind == TRIALS) {
        let left = Vec::from_iter(file_names(&worktree.join(trials)));
        if !left.is_empty() {
            let left = left.join(MSG_LIST_JOIN);
            println!("{MSG_LAND_TRIALS_LEFT}{trials}: {left}");
        }
    }
    let whole = whole_size(&[main.to_path_buf()])?;
    println!("{MSG_LAND_FOLDER_SIZE}{}", gigabytes(whole));
    Ok(())
}
