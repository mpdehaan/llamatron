// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sorting a file's imports leaves nothing for the check of import groups to report, and leaves a file as it is whose
//! comment is among its imports.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_checks::{import_groups, import_sorting};

use crate::read_with;

const SORTING_FOLDER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../scratch/tests/import_sorting"
);
const MIXED: &str = "//! A file.

use crate::own::Thing;
use syn::Item;
use std::fs;

use std::path::Path;
use syn::{File, Item};
#[cfg(test)]
use std::path::PathBuf;

mod inner {
    use super::Thing;
    use std::io;
}
";
const SORTED: &str = "//! A file.

use std::fs;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

use syn::{File, Item};

use crate::own::Thing;

mod inner {
    use std::io;

    use super::Thing;
}
";
const COMMENTED: &str = "use syn::Item;\n// Why std is after it.\nuse std::fs;\n";

/// A file of the scratch folder written for one test.
#[cfg(test)]
fn written(name: &str, text: &str) -> PathBuf {
    std::fs::create_dir_all(SORTING_FOLDER).expect("the tests' folder is made");
    let path = Path::new(SORTING_FOLDER).join(name);
    std::fs::write(&path, text).expect("the file is written");
    path
}

#[test]
fn a_files_imports_are_put_in_their_blocks_with_a_modules_names_in_one_line() {
    let path = written("mixed.rs", MIXED);
    let report = read_with(import_sorting::run, &[&path]);
    assert_eq!(report.printed, path.display().to_string());
    let sorted = std::fs::read_to_string(&path).expect("the file reads");
    assert_eq!(sorted, SORTED);
    assert_eq!(read_with(import_groups::run, &[&path]).printed, "");
    assert_eq!(read_with(import_sorting::run, &[&path]).printed, "");
}

#[test]
fn a_file_with_a_comment_among_its_imports_is_refused_and_left_as_it_is() {
    let path = written("commented.rs", COMMENTED);
    let report = read_with(import_sorting::run, &[&path]);
    assert_ne!(report.code, ExitCode::SUCCESS);
    let left = std::fs::read_to_string(&path).expect("the file reads");
    assert_eq!(left, COMMENTED);
}
