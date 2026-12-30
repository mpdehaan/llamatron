// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The landing of a branch onto main, the only way code reaches main: the branch rebased onto main and checked as it
//! then is, and main moved forward to it where main did not move meanwhile. A landing has the lock from before its
//! rebase until it ends.

use std::fs::File;
use std::path::{Path, PathBuf};

use super::plan::Plan;
use super::run_lock::take_lock;
use crate::constants::test_plan::{
    FILES_NOT_COMMITTED, LANDING_LOCK, LIST_WORKTREES, MOVE_FORWARD, REBASE,
};
use crate::constants::worktrees::{BRANCHES, MAIN_BRANCH};
use crate::program_output::git;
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
    let branch = git(top, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if branch == MAIN_BRANCH {
        return Err(ERR_LAND_ON_MAIN.to_string());
    }
    let mut status = FILES_NOT_COMMITTED.to_vec();
    status.extend(plan.checked_files.iter().map(String::as_str));
    if !git(top, &status)?.is_empty() {
        return Err(ERR_LAND_NOT_COMMITTED.to_string());
    }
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
    Ok(Landed {
        main_checkout,
        checked,
        _lock: lock,
    })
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
    use std::fs;

    use super::super::testing::plan;
    use super::*;
    use crate::constants::shell_command::SCRATCH;
    use crate::constants::worktrees::{ADD, NEW_BRANCH, QUIET, WORKTREE};
    use crate::shell_command::testing::{commit_once, run_git, test_repository};
    use crate::workspace::PROGRAM_SOURCE;

    /// The branch the tests land, and the file it adds.
    const BRANCH: &str = "a-lane";
    const ADDED: &str = "src/added.txt";

    /// A main checkout with main in it, and a worktree of the branch to land, which adds one file.
    fn checkout_and_worktree(name: &str) -> (PathBuf, PathBuf) {
        let main = test_repository(name);
        commit_once(&main);
        let worktree = main.join(SCRATCH).join(BRANCH);
        let place = worktree.to_string_lossy();
        run_git(&main, &[WORKTREE, ADD, QUIET, NEW_BRANCH, BRANCH, &place]);
        commit_file(&worktree, "the branch's text");
        (main, worktree)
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
    }
}
