// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every set the tests start from, the comparisons' sets and every demo in `examples/` opens and plays (the sets made to
//! be refused kept apart in `refused/`): each is read, corrected where it holds a
//! value with an allowed one near it, and played into clips without a problem. What lasts of a change to the layout or a
//! new setting is held here, by every set, rather than by a test of the change.

use std::path::{Path, PathBuf};

use llamatron_names::words;
use llamatron_tracker::document::Document;

/// The folders of sets the tests and the comparisons start from, each beside the crate it serves, and the demos' folder,
/// whose sets stand in folders of their own, every one read.
const SET_FOLDERS: [&str; 2] = ["tests/data", "../compare/sets"];
const DEMO_FOLDER: &str = "../../examples";
/// A set file's extension.
const SET_EXTENSION: &str = words::YML;

/// Every set file in the folders.
fn every_set() -> Vec<PathBuf> {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sets = Vec::new();
    for folder in SET_FOLDERS {
        let entries = std::fs::read_dir(crate_folder.join(folder)).unwrap_or_else(|problem| {
            #[expect(
                clippy::panic,
                reason = "a folder of sets the test cannot read is the test's own failure"
            )]
            {
                panic!("{folder}: {problem}")
            }
        });
        for entry in entries.flatten() {
            let path = entry.path();
            if is_set(&path) {
                sets.push(path);
            }
        }
    }
    sets_within(&crate_folder.join(DEMO_FOLDER), &mut sets);
    sets.sort();
    sets
}

/// Whether a path is a set file.
fn is_set(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()) == Some(SET_EXTENSION)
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

/// Every set, every demo among them, opens and plays its songs into clips: a demo that cannot is a critical bug.
#[test]
fn every_set_opens_and_plays() {
    let sets = every_set();
    assert!(!sets.is_empty(), "the sets are found");
    let mut failing = Vec::new();
    for path in sets {
        match Document::open_corrected(&path) {
            Ok(opened) => {
                if let Err(problem) = opened.document.rendered() {
                    failing.push(format!("{} does not play: {problem}", path.display()));
                }
            }
            Err(problem) => failing.push(format!("{} does not open: {problem}", path.display())),
        }
    }
    assert!(failing.is_empty(), "{failing:#?}");
}
