// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests of the built-in synths that go through a list, such as every preset, and read a file or play a set.

mod controls;
mod mark_sources;
mod presets;

use libtest_mimic::Trial;

/// The tests of every file of this folder.
pub(crate) fn tests() -> Vec<Trial> {
    let files = [controls::tests, mark_sources::tests, presets::tests];
    files.into_iter().flat_map(|tests| tests()).collect()
}
