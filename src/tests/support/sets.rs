// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every set file the tests and the comparisons start from, and every demo in `examples/`, found by walking their
//! folders (the sets made to be refused stand apart in `refused/`).

use std::path::{Path, PathBuf};

use crate::from_top;
use crate::test_names::{DEMOS_FOLDER, YML};

/// The folders of sets the tests and the comparisons start from, from the repository's top folder.
const SET_FOLDERS: [&str; 5] = [
    "src/tests/data/opening",
    "src/tests/data/playing",
    "src/tests/data/exporting",
    "src/tests/data/pages",
    "development/comparisons/sets",
];

/// Every set file in the folders, and every demo, in the order of their paths.
pub fn every_set() -> Vec<PathBuf> {
    let mut sets = Vec::new();
    for folder in SET_FOLDERS {
        let entries = std::fs::read_dir(from_top(folder))
            .unwrap_or_else(|problem| panic!("{folder}: {problem}"));
        for entry in entries.flatten() {
            let path = entry.path();
            if is_set(&path) {
                sets.push(path);
            }
        }
    }
    sets.extend(every_demo());
    sets.sort();
    sets
}

/// Every demo in `examples/`, which stand in folders of their own.
pub fn every_demo() -> Vec<PathBuf> {
    let mut demos = Vec::new();
    sets_within(&from_top(DEMOS_FOLDER), &mut demos);
    demos
}

/// Whether a path is a set file.
fn is_set(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some(YML)
}

/// Every set file in a folder and the folders inside it.
fn sets_within(folder: &Path, sets: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sets_within(&path, sets);
        } else if is_set(&path) {
            sets.push(path);
        }
    }
}
