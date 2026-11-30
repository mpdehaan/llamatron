// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether this program was built before the latest change to the code it is built from: nothing it reads, measures or
//! shows may come from an older build (.claude/rules/COMMUNICATION.md, B9), so it refuses to run until rebuilt.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use llamatron_names::workspace::{BUILD_OUTPUT, CHECKS_CRATE, MANIFEST, RUST_EXTENSION, TESTS};

/// Folders of the workspace this program is not built from: the build's own output, the checks, a program of their own,
/// and the tests, which go into test builds alone; and every folder whose name starts with a dot, such as a cache.
const NOT_BUILT_FROM: [&str; 3] = [BUILD_OUTPUT, CHECKS_CRATE, TESTS];
const HIDDEN_START: char = '.';

/// The first file of the code this program is built from changed after it was built, where one did.
pub(super) fn newer_code() -> Option<PathBuf> {
    let built = modified(&std::env::current_exe().ok()?)?;
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?;
    newer_in(workspace, built)
}

/// The first code file under a folder changed after a time, its folders searched in turn.
fn newer_in(folder: &Path, built: SystemTime) -> Option<PathBuf> {
    for entry in std::fs::read_dir(folder).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let found = is_built_from(&path).then(|| newer_in(&path, built));
            if let Some(found) = found.flatten() {
                return Some(found);
            }
        } else if is_code(&path) && modified(&path).is_some_and(|time| time > built) {
            return Some(path);
        }
    }
    None
}

/// Whether a folder may hold code this program is built from.
fn is_built_from(folder: &Path) -> bool {
    let name = folder
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    !name.starts_with(HIDDEN_START) && !NOT_BUILT_FROM.contains(&name)
}

/// Whether a change to a file rebuilds the program.
fn is_code(path: &Path) -> bool {
    let rust = path
        .extension()
        .is_some_and(|extension| extension == RUST_EXTENSION);
    rust || path.file_name().is_some_and(|name| name == MANIFEST)
}

/// When a file last changed.
fn modified(path: &Path) -> Option<SystemTime> {
    path.metadata().ok()?.modified().ok()
}
