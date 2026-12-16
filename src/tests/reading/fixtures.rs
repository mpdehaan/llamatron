// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sets every crate's tests start from are sets the program takes: each plays, saves and reads back as it was.

use std::path::{Path, PathBuf};

use llamatron_document::testing::fixtures::{Fixture, FIXTURES};
use llamatron_engine::realizer::TEST_SEED;
use llamatron_playback::testing::rendered_song;

/// Where the walk saves each fixture, in the top folder's scratch folder, which git ignores.
const WORKING_FOLDER: &str = "../../scratch/fixtures_tests";

fn saved_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKING_FOLDER).join(format!("{name}.yml"))
}

/// Every fixture is a set the program takes: its song plays, it saves, and the file reads back as the set it holds.
#[test]
fn every_fixture_plays_saves_and_reads_back_as_the_set_it_holds() {
    for Fixture { name, build } in FIXTURES {
        let mut document = build();
        if let Err(problem) = rendered_song(&document, Some(TEST_SEED)) {
            panic!("{name} does not play: {problem}");
        }
        let path = saved_path(name);
        document.save(&path).unwrap_or_else(|problem| panic!("{name}: {problem}"));
        assert!(document.mark_saved_if_file_matches(), "{name} reads back as it was");
    }
}
