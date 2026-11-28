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
/// What the test reports of a thread whose set panicked as it played.
const PANICKED: &str = "a set panicked as it opened or played";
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

/// Why a set does not open or play its songs into clips, or None where it does.
fn problem_of(path: &Path) -> Option<String> {
    match Document::open_corrected(path) {
        Ok(opened) => opened
            .document
            .rendered()
            .err()
            .map(|problem| format!("{} does not play: {problem}", path.display())),
        Err(problem) => Some(format!("{} does not open: {problem}", path.display())),
    }
}

/// Every set, every demo among them, opens and plays its songs into clips: a demo that cannot is a critical bug. The
/// sets are shared among threads, one a core, since each plays on its own and they are many.
#[test]
fn every_set_opens_and_plays() {
    let sets = every_set();
    assert!(!sets.is_empty(), "the sets are found");
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let share = sets.len().div_ceil(threads);
    let mut failing: Vec<String> = std::thread::scope(|scope| {
        let workers: Vec<_> = sets
            .chunks(share)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .filter_map(|path| problem_of(path))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_else(|_| vec![PANICKED.to_string()]))
            .collect()
    });
    failing.sort();
    assert!(failing.is_empty(), "{failing:#?}");
}
