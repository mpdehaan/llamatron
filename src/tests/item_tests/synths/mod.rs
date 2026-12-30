// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests of the built-in synths that go through a list, such as every type of oscillators.

mod controls;
mod every_note;
mod live_edits;
mod mark_sources;
mod matrix_offers;
mod presets;
mod random_keys;
mod smoothing;
mod struck_notes;
mod sweeps;
mod texture_space;

use libtest_mimic::Trial;

/// The tests of every file of this folder.
pub(crate) fn tests() -> Vec<Trial> {
    let files = [
        controls::tests,
        every_note::tests,
        live_edits::tests,
        mark_sources::tests,
        matrix_offers::tests,
        presets::tests,
        random_keys::tests,
        smoothing::tests,
        struck_notes::tests,
        sweeps::tests,
        texture_space::tests,
    ];
    files.into_iter().flat_map(|tests| tests()).collect()
}
