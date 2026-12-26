// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The landing of a branch onto main, the only way code reaches main, one at a time however many work lanes there are:
//! the branch rebased onto main and checked as it then is, and main moved forward to it where no other landing moved
//! main meanwhile. A landing has the lock, a folder that only one can make, from before its rebase until it ends.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};
use std::time::Duration;
use std::{fs, thread};

use super::plan::Plan;
use crate::constants::shell_command::{SCRATCH, SHELL};
use crate::constants::test_plan::{
    FILES_NOT_COMMITTED, LIST_PROCESSES, LIST_WORKTREES, LOCK, MOVE_FORWARD, OWNER, REBASE,
    TAKING_OVER,
};
use crate::constants::worktrees::{BRANCHES, MAIN_BRANCH};
use crate::program_output::{git, output_of};
use crate::test_times::problem_at;
use crate::text::{
    ERR_LAND_CONFLICT, ERR_LAND_LOCKED, ERR_LAND_MAIN_MOVED, ERR_LAND_NOT_COMMITTED,
    ERR_LAND_NO_MAIN, ERR_LAND_ON_MAIN, MSG_LAND_LOCK_TAKEN_OVER, MSG_LAND_WAITING,
};

/// What removes a landing's own lock once the landing has ended, however it ended: a shell that waits for the end of
/// its input, which the landing's process has open, and that goes on where a signal ends the landing.
const REMOVE_AT_END: &str = r#"trap '' HUP INT TERM; cat > /dev/null
if [ "$(cat "$1/owner")" = "$2" ]; then rm -f "$1/owner"; rmdir "$1"; fi"#;

/// How long a landing waits for another to end, and how often it asks.
#[derive(Clone, Copy)]
pub(super) struct Patience {
    pub(super) limit: Duration,
    pub(super) step: Duration,
}

/// A branch landed on main: the folder main is checked out in, and what its check gave back. The lock is the landing's
/// until this goes.
pub(super) struct Landed<T> {
    pub(super) main_checkout: PathBuf,
    pub(super) checked: T,
    _lock: LandingLock,
}

/// Land the branch checked out in a folder: refused on main and where a file the check reads is not committed, and
/// stopped with main as it was where the rebase meets a conflict, the check fails or main moved during it.
pub(super) fn land<T>(
    top: &Path,
    plan: &Plan,
    patience: Patience,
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
    let lock = LandingLock::take(&main_checkout.join(SCRATCH), &branch, patience)?;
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

/// The one landing's lock, removed when the landing ends.
struct LandingLock {
    remover: Child,
}

impl LandingLock {
    /// Take the lock, once the landing that has it ends, or at once where that one was killed; an error where it does
    /// not end within the time the landing waits.
    fn take(scratch: &Path, branch: &str, patience: Patience) -> Result<LandingLock, String> {
        let lock = scratch.join(LOCK);
        let own_name = format!("{branch} {}", process::id());
        fs::create_dir_all(scratch).map_err(problem_at(scratch.display()))?;
        let mut waited = Duration::ZERO;
        while !has_taken(&lock, &own_name)? {
            let other = fs::read_to_string(lock.join(OWNER)).unwrap_or_default();
            let other = other.trim();
            if waited >= patience.limit {
                return Err(format!("{ERR_LAND_LOCKED}{other}"));
            }
            println!("{MSG_LAND_WAITING}{other}");
            thread::sleep(patience.step);
            waited += patience.step;
        }
        let mut remover = Command::new(SHELL);
        remover
            .args(["-c", REMOVE_AT_END, SHELL])
            .arg(&lock)
            .arg(&own_name);
        let remover = remover
            .stdin(Stdio::piped())
            .spawn()
            .map_err(problem_at(SHELL))?;
        Ok(LandingLock { remover })
    }
}

impl Drop for LandingLock {
    fn drop(&mut self) {
        drop(self.remover.stdin.take());
        // The lock is removed by the time the landing says how it ended; a shell that failed has said so itself.
        let _ = self.remover.wait();
    }
}

/// Whether the lock is now this landing's, made new or taken over, its name written in it.
fn has_taken(lock: &Path, own_name: &str) -> Result<bool, String> {
    let write_name = || fs::write(lock.join(OWNER), own_name).map_err(problem_at(lock.display()));
    match fs::create_dir(lock) {
        Ok(()) => return write_name().map(|()| true),
        Err(problem) if problem.kind() == ErrorKind::AlreadyExists => {}
        Err(problem) => return Err(problem_at(lock.display())(problem)),
    }
    let asking = lock.with_file_name(TAKING_OVER);
    if fs::create_dir(&asking).is_err() {
        return Ok(false);
    }
    let killed = killed_owner(lock);
    let written = killed.as_ref().map_or(Ok(()), |killed| {
        println!("{MSG_LAND_LOCK_TAKEN_OVER}{killed}");
        write_name()
    });
    fs::remove_dir(&asking).map_err(problem_at(asking.display()))?;
    written.map(|()| killed.is_some())
}

/// The name of the landing that has the lock, where its process no longer runs; none where it runs, or has not
/// written its name yet.
fn killed_owner(lock: &Path) -> Option<String> {
    let owner = fs::read_to_string(lock.join(OWNER)).ok()?;
    let process = owner.split_whitespace().last()?;
    let is_running = output_of(Command::new(LIST_PROCESSES).args(["-p", process])).is_ok();
    (!is_running).then(|| owner.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::super::testing::{plan, test_folder};
    use super::*;
    use crate::constants::worktrees::{ADD, NEW_BRANCH, QUIET, WORKTREE};
    use crate::shell_command::testing::{commit_once, run_git, test_repository};
    use crate::workspace::PROGRAM_SOURCE;

    const AT_ONCE: Patience = Patience {
        limit: Duration::ZERO,
        step: Duration::ZERO,
    };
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
        let landed = land(worktree, &plan(), AT_ONCE, check);
        landed.err().unwrap_or_default()
    }

    #[test]
    fn a_landing_checks_the_branch_rebased_on_main_moves_main_to_it_and_removes_its_lock() {
        let (main, worktree) = checkout_and_worktree("landing-lands");
        commit_once(&main);
        let main_before = commit_of(&main);
        let check = || {
            assert_eq!(run_git(&worktree, &["rev-parse", "HEAD~1"]), main_before);
            assert!(main.join(SCRATCH).join(LOCK).join(OWNER).exists());
            Ok(())
        };
        let landed = land(&worktree, &plan(), AT_ONCE, check).expect("the branch lands");
        assert_eq!(commit_of(&main), commit_of(&worktree));
        drop(landed);
        assert!(!main.join(SCRATCH).join(LOCK).exists());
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
    fn a_landing_whose_check_fails_whose_main_moved_or_whose_rebase_conflicts_leaves_main_and_no_lock(
    ) {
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
        assert!(!main.join(SCRATCH).join(LOCK).exists());
    }

    /// A lock that a landing of a process number has, in a scratch folder of the test's own.
    fn locked_by(name: &str, process: u32) -> PathBuf {
        let scratch = test_folder(name);
        fs::create_dir_all(scratch.join(LOCK)).expect("the lock is made");
        let owner = format!("lane2 {process}\n");
        fs::write(scratch.join(LOCK).join(OWNER), owner).expect("it is named");
        scratch
    }

    #[test]
    fn a_landing_waits_while_another_runs_then_gives_up_naming_it_and_leaves_its_lock() {
        let scratch = locked_by("landing-lock-waits", process::id());
        let (limit, step) = (20, 10);
        let patience = Patience {
            limit: Duration::from_millis(limit),
            step: Duration::from_millis(step),
        };
        let refused = LandingLock::take(&scratch, BRANCH, patience).err();
        let named = format!("{ERR_LAND_LOCKED}lane2 {}", process::id());
        assert_eq!(refused, Some(named));
        assert!(scratch.join(LOCK).join(OWNER).exists());
    }

    #[test]
    fn the_lock_of_a_landing_that_was_killed_is_taken_over() {
        let mut shell = Command::new(SHELL);
        let mut ended = shell
            .arg("--version")
            .stdout(Stdio::null())
            .spawn()
            .expect("it starts");
        ended.wait().expect("the program ends");
        let scratch = locked_by("landing-lock-killed", ended.id());
        let lock = LandingLock::take(&scratch, BRANCH, AT_ONCE).expect("it is taken over");
        let owner = fs::read_to_string(scratch.join(LOCK).join(OWNER)).expect("it is named");
        assert_eq!(owner, format!("{BRANCH} {}", process::id()));
        drop(lock);
        assert!(!scratch.join(LOCK).exists());
    }

    #[test]
    fn a_lock_not_named_yet_is_not_taken_over() {
        let scratch = test_folder("landing-lock-unnamed");
        fs::create_dir_all(scratch.join(LOCK)).expect("the lock is made");
        assert!(LandingLock::take(&scratch, BRANCH, AT_ONCE).is_err());
    }
}
