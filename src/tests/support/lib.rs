// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests share: where the sets are and a set read from its file, and the built-in sounds made as data.

use std::path::{Path, PathBuf};

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::test_names::SETS_FOLDER;

pub mod accompaniments;
pub mod sounds;

/// A path from the repository's top folder.
pub fn from_top(path: &str) -> PathBuf {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = crate_folder.parent().expect("the crate is in src");
    let top = crates.parent().expect("src is in the top folder");
    top.join(path)
}

/// Where a file of the tests' sets is, by its folder and its name, such as playing/keyswitched.yml.
pub fn set_path(set: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(SETS_FOLDER)
        .join(set)
}

/// The text of one of the tests' sets.
pub fn set_text(set: &str) -> String {
    std::fs::read_to_string(set_path(set)).expect("the set is there")
}

/// One of the tests' sets, read as it is written.
pub fn read_set(set: &str) -> Setlist {
    Setlist::read_text(&set_text(set)).expect("the set is valid")
}
