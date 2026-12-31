// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The locks that let one process at a time do a thing in a copy of the repository, or in all of them. The system frees
//! a lock when the process that has it ends, however it ends.

use std::fs::{self, File, TryLockError};
use std::path::Path;

use crate::constants::shell_command::SCRATCH;
use crate::test_times::problem_at;

/// Take a lock of a copy of the repository, saying first that this waits where another process has it; it is free again
/// once the file given is dropped.
pub(crate) fn take_lock(top: &Path, lock: &str, waits: &str) -> Result<File, String> {
    let path = top.join(SCRATCH).join(lock);
    let folder = path.with_file_name("");
    fs::create_dir_all(&folder).map_err(problem_at(folder.display()))?;
    let file = File::create(&path).map_err(problem_at(path.display()))?;
    let locked = match file.try_lock() {
        Err(TryLockError::WouldBlock) => {
            println!("{waits}");
            file.lock()
        }
        Err(TryLockError::Error(problem)) => Err(problem),
        Ok(()) => Ok(()),
    };
    locked.map_err(problem_at(path.display()))?;
    Ok(file)
}

/// Whether another process has a lock of a copy of the repository.
pub(crate) fn is_taken(top: &Path, lock: &str) -> bool {
    let file = File::open(top.join(SCRATCH).join(lock));
    file.is_ok_and(|file| matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock)))
}
