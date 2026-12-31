// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every set file the tests and the comparisons start from, and every demo in `examples/`, found by walking their
//! folders, those the tests read that are no whole set, or are made to be refused, left out.

use std::path::{Path, PathBuf};

use crate::from_top;
use crate::test_names::{DEMOS_FOLDER, YML};

/// The folders of sets the tests and the comparisons start from, those in their own folders too, from the repository's
/// top folder.
const SET_FOLDERS: [&str; 2] = ["src/tests_sets/data", "development/comparisons/sets"];
/// What is left out: the sets made to be refused, the sounds a synth's controls are tried on, and a text of the file
/// format that holds no song.
const LEFT_OUT: [&str; 3] = [
    "src/tests_sets/data/refused",
    "src/tests_sets/data/sounds",
    "src/tests_sets/data/reading/order_and_quoting.yml",
];

/// Every set file in the folders but those left out, and every demo, in the order of their paths.
pub fn every_set() -> Vec<PathBuf> {
    let mut sets = Vec::new();
    for folder in SET_FOLDERS {
        add_sets_within(&from_top(folder), &mut sets);
    }
    sets.extend(every_demo());
    sets.sort();
    sets
}

/// Every demo in `examples/`, which stand in folders of their own.
pub fn every_demo() -> Vec<PathBuf> {
    let mut demos = Vec::new();
    add_sets_within(&from_top(DEMOS_FOLDER), &mut demos);
    demos
}

/// Whether a path is a set file.
fn is_set(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some(YML)
}

/// Whether a path is one left out of the sets.
fn is_left_out(path: &Path) -> bool {
    LEFT_OUT.iter().any(|left_out| path == from_top(left_out))
}

/// Add every set file in a folder and the folders inside it but those left out.
fn add_sets_within(folder: &Path, sets: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder)
        .unwrap_or_else(|problem| panic!("{}: {problem}", folder.display()));
    let paths = entries.flatten().map(|entry| entry.path());
    for path in paths.filter(|path| !is_left_out(path)) {
        if path.is_dir() {
            add_sets_within(&path, sets);
        } else if is_set(&path) {
            sets.push(path);
        }
    }
}
