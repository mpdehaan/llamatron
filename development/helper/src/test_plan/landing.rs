// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The landing of a branch onto main, the only way code reaches main: the branch rebased onto main and checked as it
//! then is, main moved forward to it where main did not move meanwhile, and the worktree's temporary files deleted. A
//! landing has the lock from before its rebase until it ends.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use super::plan::Plan;
use super::run_lock::take_lock;
use crate::constants::made_paths::TEMPORARY;
use crate::constants::test_plan::{LANDING_LOCK, LIST_WORKTREES, REBASE};
use crate::constants::worktrees::{BRANCHES, FILES_NOT_COMMITTED, MAIN_BRANCH, MOVE_FORWARD};
use crate::made_paths::paths_where;
use crate::program_output::git;
use crate::test_times::problem_at;
use crate::text::{
    ERR_LAND_CONFLICT, ERR_LAND_MAIN_MOVED, ERR_LAND_NOT_COMMITTED, ERR_LAND_NO_MAIN,
    ERR_LAND_ON_MAIN, MSG_LAND_WAITS,
};

/// A branch landed on main: the folder main is checked out in, and what its check gave back. The lock is the landing's
/// until this goes.
pub(super) struct Landed<T> {
    pub(super) main_checkout: PathBuf,
    pub(super) checked: T,
    _lock: File,
}

/// Land the branch checked out in a folder: refused on main and where a file the check reads is not committed, and
/// stopped with main as it was where the rebase meets a conflict, the check fails or main moved during it.
pub(super) fn land<T>(
    top: &Path,
    plan: &Plan,
    check: impl FnOnce() -> Result<T, String>,
) -> Result<Landed<T>, String> {
    let branch = checked_out_branch(top)?;
    refuse_unready(top, plan)?;
    let main_checkout = main_checkout(top)?;
    let lock = take_lock(&main_checkout, LANDING_LOCK, MSG_LAND_WAITS)?;
    let main_commit = || git(top, &["rev-parse", MAIN_BRANCH]);
    let main_before = main_commit()?;
    if let Err(problem) = git(top, &[REBASE, &main_before]) {
        git(top, &[REBASE, "--abort"])?;
        return Err(format!("{problem}\n{ERR_LAND_CONFLICT}"));
    }
    let checked = check()?;
    if main_commit()? != main_before {
        return Err(ERR_LAND_MAIN_MOVED.to_string());
    }
    let forward = [&MOVE_FORWARD[..], &[&branch]].concat();
    println!("{}", git(&main_checkout, &forward)?);
    delete_temporary(top)?;
    Ok(Landed {
        main_checkout,
        checked,
        _lock: lock,
    })
}

/// Refuse a folder that main is checked out in, or where a file that the check reads is not committed.
pub(super) fn refuse_unready(top: &Path, plan: &Plan) -> Result<(), String> {
    if checked_out_branch(top)? == MAIN_BRANCH {
        return Err(ERR_LAND_ON_MAIN.to_string());
    }
    let mut status = FILES_NOT_COMMITTED.to_vec();
    status.extend(plan.checked_files.iter().map(String::as_str));
    if !git(top, &status)?.is_empty() {
        return Err(ERR_LAND_NOT_COMMITTED.to_string());
    }
    Ok(())
}

pub(super) fn checked_out_branch(top: &Path) -> Result<String, String> {
    git(top, &["rev-parse", "--abbrev-ref", "HEAD"])
}

/// Delete the temporary files of a copy of the repository.
fn delete_temporary(top: &Path) -> Result<(), String> {
    for folder in paths_where(|kind| kind == TEMPORARY) {
        let folder = top.join(folder);
        if folder.exists() {
            fs::remove_dir_all(&folder).map_err(problem_at(folder.display()))?;
        }
    }
    Ok(())
}

/// The folder that main is checked out in, as git lists a repository's worktrees.
fn main_checkout(top: &Path) -> Result<PathBuf, String> {
    let listed = git(top, &LIST_WORKTREES)?;
    let main = format!("branch {BRANCHES}{MAIN_BRANCH}");
    let tree = listed
        .split("\n\n")
        .find(|tree| tree.lines().any(|line| line == main));
    let folder = tree.and_then(|tree| tree.lines().next()?.strip_prefix("worktree "));
    folder
        .map(PathBuf::from)
        .ok_or_else(|| ERR_LAND_NO_MAIN.to_string())
}

#[cfg(test)]
mod tests {
    use super::super::testing::plan;
    use super::*;
    use crate::constants::shell_command::SCRATCH;
    use crate::constants::worktrees::{ADD, NEW_BRANCH, QUIET, WORKTREE};
    use crate::shell_command::testing::{commit_once, run_git, test_repository};
    use crate::workspace::PROGRAM_SOURCE;

    /// The branch the tests land, the file it adds, and a temporary file of its worktree and one that lasts.
    const BRANCH: &str = "a-lane";
    const ADDED: &str = "src/added.txt";
    const TEMPORARY_FILE: &str = "scratch/run/notes.txt";
    const LASTING_FILE: &str = "scratch/reviews/plan.md";

    /// A main checkout with main in it, and a worktree of the branch to land, which adds one file, with a temporary file
    /// and one that lasts beside it.
    fn checkout_and_worktree(name: &str) -> (PathBuf, PathBuf) {
        let main = test_repository(name);
        commit_once(&main);
        let worktree = main.join(SCRATCH).join(BRANCH);
        let place = worktree.to_string_lossy();
        run_git(&main, &[WORKTREE, ADD, QUIET, NEW_BRANCH, BRANCH, &place]);
        commit_file(&worktree, "the branch's text");
        for file in [TEMPORARY_FILE, LASTING_FILE].map(|file| worktree.join(file)) {
            fs::create_dir_all(file.with_file_name("")).expect("the folder is made");
            fs::write(file, BRANCH).expect("the file is written");
        }
        (main, worktree)
    }

    /// Whether a worktree has its temporary file and the one that lasts.
    fn has_made_files(worktree: &Path) -> (bool, bool) {
        let is_there = |file: &str| worktree.join(file).exists();
        (is_there(TEMPORARY_FILE), is_there(LASTING_FILE))
    }

    /// Commit the added file with a text, on the branch a folder is on.
    fn commit_file(folder: &Path, text: &str) {
        fs::create_dir_all(folder.join(PROGRAM_SOURCE)).expect("the folder is made");
        fs::write(folder.join(ADDED), text).expect("the file is written");
        run_git(folder, &[ADD, ADDED]);
        commit_once(folder);
    }

    fn commit_of(folder: &Path) -> String {
        run_git(folder, &["rev-parse", "HEAD"])
    }

    /// The error of a landing whose check does what is given.
    fn refused(worktree: &Path, check: impl FnOnce() -> Result<(), String>) -> String {
        let landed = land(worktree, &plan(), check);
        landed.err().unwrap_or_default()
    }

    #[test]
    fn a_landing_checks_the_branch_rebased_on_main_and_moves_main_to_it() {
        let (main, worktree) = checkout_and_worktree("landing-lands");
        commit_once(&main);
        let main_before = commit_of(&main);
        let check = || {
            assert_eq!(run_git(&worktree, &["rev-parse", "HEAD~1"]), main_before);
            Ok(())
        };
        land(&worktree, &plan(), check).expect("the branch lands");
        assert_eq!(commit_of(&main), commit_of(&worktree));
        assert_eq!(has_made_files(&worktree), (false, true));
    }

    #[test]
    fn a_landing_from_main_or_with_code_not_committed_is_refused_before_it_checks() {
        let (main, worktree) = checkout_and_worktree("landing-refused");
        assert_eq!(refused(&main, || panic!("it checks")), ERR_LAND_ON_MAIN);
        fs::write(worktree.join("src/more.txt"), "more text").expect("the file is written");
        let refusal = refused(&worktree, || panic!("it checks"));
        assert_eq!(refusal, ERR_LAND_NOT_COMMITTED);
    }

    #[test]
    fn a_landing_whose_check_fails_whose_main_moved_or_whose_rebase_conflicts_leaves_main() {
        let (main, worktree) = checkout_and_worktree("landing-stopped");
        let before = commit_of(&main);
        let failure = refused(&worktree, || Err("it failed".to_string()));
        assert_eq!((failure.as_str(), commit_of(&main)), ("it failed", before));
        let moves_main = || {
            commit_file(&main, "main's text");
            Ok(())
        };
        assert_eq!(refused(&worktree, moves_main), ERR_LAND_MAIN_MOVED);
        let commits = (commit_of(&main), commit_of(&worktree));
        let conflict = refused(&worktree, || panic!("it checks"));
        assert!(conflict.ends_with(ERR_LAND_CONFLICT), "{conflict}");
        assert_eq!((commit_of(&main), commit_of(&worktree)), commits);
        assert_eq!(has_made_files(&worktree), (true, true));
    }
}
