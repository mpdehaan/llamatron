// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a development tool was built before the latest change to the code it is built from, which the list of source
//! files that a build leaves beside each program names.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::rust_names::{BUILT_FROM_EXTENSION, MANIFEST};

/// What parts the program's own path from its source files in the list that a build leaves beside the program.
const BUILT_FROM_SEPARATOR: &str = ": ";

/// The first file of the code this program is built from changed after it was built, where one did: each source file
/// the build named in the list it leaves beside the program, and the manifest of each crate they are in. A crate of
/// the workspace this program is not built from, such as the window's, leaves it fresh.
pub(super) fn newer_code() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let built = modified(&program)?;
    let listed = std::fs::read_to_string(program.with_extension(BUILT_FROM_EXTENSION)).ok()?;
    built_from(&listed)
        .into_iter()
        .find(|path| modified(path).is_some_and(|time| time > built))
}

/// The source files a build's list names after its program's own name, with the manifest of each one's crate.
fn built_from(listed: &str) -> BTreeSet<PathBuf> {
    let sources = listed
        .split_once(BUILT_FROM_SEPARATOR)
        .map(|(_, sources)| sources)
        .unwrap_or_default();
    let mut files = BTreeSet::new();
    for source in sources.split_whitespace().map(Path::new) {
        let manifest = source
            .ancestors()
            .map(|folder| folder.join(MANIFEST))
            .find(|manifest| manifest.is_file());
        files.extend(manifest);
        files.insert(source.to_path_buf());
    }
    files
}

/// When a file last changed.
pub fn modified(path: &Path) -> Option<SystemTime> {
    path.metadata().ok()?.modified().ok()
}

#[cfg(test)]
mod tests {
    use std::fs::File;

    use super::*;

    /// A crate's folder in the top folder's scratch folder, two above this crate's.
    const LISTED_CRATE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scratch/tests/fresh_crate"
    );
    const CODE_FILE: &str = "code.rs";
    const PROGRAM: &str = "built/program";

    #[test]
    fn a_build_is_from_the_sources_its_list_names_and_their_crates_manifests_alone() {
        let folder = Path::new(LISTED_CRATE);
        std::fs::create_dir_all(folder).unwrap();
        File::create(folder.join(MANIFEST)).unwrap();
        let source = folder.join(CODE_FILE);
        let program = folder.join(PROGRAM);
        let listed = format!(
            "{}{BUILT_FROM_SEPARATOR}{}",
            program.display(),
            source.display()
        );
        let expected = BTreeSet::from([folder.join(MANIFEST), source]);
        assert_eq!(built_from(&listed), expected);
    }
}
