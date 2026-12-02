// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sets the tracker's tests read, which stand with the tests of the whole program in the top folder's `tests/data/`.

use std::path::{Path, PathBuf};

use llamatron_model::objects::setlist::Setlist;

/// Where the sets are, from the tracker's crate.
const SETS_FOLDER: &str = "../../tests/data";

/// Where one of the sets is, by its folder and its name, such as pages/one_clip_set.yml.
pub(crate) fn set_path(set: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(SETS_FOLDER)
        .join(set)
}

/// One of the sets, read as it is written.
pub(crate) fn read_set(set: &str) -> Setlist {
    let text = std::fs::read_to_string(set_path(set)).expect("the set is there");
    Setlist::read_text(&text).expect("the set is valid")
}
