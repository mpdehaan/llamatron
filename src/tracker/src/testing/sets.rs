// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds and reads the sets that tests use.

use std::path::{Path, PathBuf};

use llamatron_model::objects::setlist::Setlist;

const SETS_FOLDER: &str = "../tests/data";

pub(crate) fn set_path(set: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(SETS_FOLDER)
        .join(set)
}

pub(crate) fn read_set(set: &str) -> Setlist {
    let text = std::fs::read_to_string(set_path(set)).expect("the set is there");
    Setlist::read_text(&text).expect("the set is valid")
}
