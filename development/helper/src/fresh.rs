// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether the code that the whole build builds, llamatron and its development tools, changed after the last whole
//! build started.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use llamatron_checks::command_line::freshness::modified;

use super::workspace::{
    ANALYSIS, BUILD_OUTPUT, BUILD_STAMP, MANIFEST, PROGRAM_SOURCE, RELEASE, RUST_EXTENSION,
    TESTING, TESTS, TESTS_FILE_END, TESTS_SETS, TESTS_SOUND, TOOLS_SOURCE,
};

/// Folders the whole build is not from: the build's own output; the tests and what they share, which go into test
/// builds alone; the analysis tool, which only its own targets build; and every folder whose name starts with a dot,
/// such as a cache.
const NOT_BUILT_FROM: [&str; 6] = [
    BUILD_OUTPUT,
    TESTS,
    TESTS_SETS,
    TESTS_SOUND,
    TESTING,
    ANALYSIS,
];
const HIDDEN_START: char = '.';

/// The first file of the program's code or of the development tools of a copy of the repository changed after its last
/// whole build started, as the stamp `make build` leaves records it; the stamp itself where there was no build.
pub(super) fn newer_than_build(top: &Path) -> Option<PathBuf> {
    let program = top.join(PROGRAM_SOURCE);
    let stamp = program.join(BUILD_OUTPUT).join(RELEASE).join(BUILD_STAMP);
    let Some(built) = modified(&stamp) else {
        return Some(stamp);
    };
    newer_in(&program, built).or_else(|| newer_in(&top.join(TOOLS_SOURCE), built))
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

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::time::Duration;

    use super::*;

    /// A folder in the one that the tests write in, from the top folder, two above this crate's.
    const TEST_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scratch/tests/fresh");
    const CODE_FILE: &str = "code.rs";
    const TESTS_FILE: &str = "code_tests.rs";
    /// Seconds after the epoch: when the code changed, and a build before and after it.
    const CHANGED: u64 = 2000;
    const BUILT_BEFORE: u64 = 1000;
    const BUILT_AFTER: u64 = 3000;

    #[test]
    fn a_code_file_changed_after_a_build_is_found_and_one_before_it_or_a_tests_file_is_not() {
        let folder = Path::new(TEST_FOLDER);
        std::fs::create_dir_all(folder).unwrap();
        let changed = SystemTime::UNIX_EPOCH + Duration::from_secs(CHANGED);
        for name in [CODE_FILE, TESTS_FILE] {
            File::create(folder.join(name))
                .unwrap()
                .set_modified(changed)
                .unwrap();
        }
        let before = SystemTime::UNIX_EPOCH + Duration::from_secs(BUILT_BEFORE);
        let after = SystemTime::UNIX_EPOCH + Duration::from_secs(BUILT_AFTER);
        assert_eq!(newer_in(folder, before), Some(folder.join(CODE_FILE)));
        assert_eq!(newer_in(folder, after), None);
    }
}
