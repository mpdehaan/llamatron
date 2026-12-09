// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether this program was built before the latest change to the code it is built from: nothing it reads, measures or
//! shows may come from an older build (.claude/rules/COMMUNICATION.md, B9), so it refuses to run until rebuilt.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::workspace::{
    BUILD_OUTPUT, MANIFEST, PROGRAM_SOURCE, RUST_EXTENSION, TESTING, TESTS, TESTS_FILE_END,
};

/// Folders this program is not built from: the build's own output, and the tests and what they share, which go into
/// test builds alone; and every folder whose name starts with a dot, such as a cache.
const NOT_BUILT_FROM: [&str; 3] = [BUILD_OUTPUT, TESTS, TESTING];
const HIDDEN_START: char = '.';

/// The first file of the code this program is built from changed after it was built, where one did: the program's
/// crates, then this crate's own code.
pub(super) fn newer_code() -> Option<PathBuf> {
    let built = modified(&std::env::current_exe().ok()?)?;
    let own_crate = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The crate stands in the folder of development tools, which stands beside the folder of the program's crates.
    let tools_folder = own_crate.parent()?;
    let program = tools_folder.parent()?.join(PROGRAM_SOURCE);
    newer_in(&program, built).or_else(|| newer_in(own_crate, built))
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

/// Whether a change to a file rebuilds the program: a manifest, or a Rust file that is not a file of tests, which goes
/// into test builds alone and so leaves the program as it was built.
fn is_code(path: &Path) -> bool {
    let rust = path
        .extension()
        .is_some_and(|extension| extension == RUST_EXTENSION);
    let of_tests = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .is_some_and(|stem| stem.ends_with(TESTS_FILE_END));
    (rust && !of_tests) || path.file_name().is_some_and(|name| name == MANIFEST)
}

/// When a file last changed.
fn modified(path: &Path) -> Option<SystemTime> {
    path.metadata().ok()?.modified().ok()
}
