// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sets tests start from, built through the program's own objects: the set the program opens, and a song the
//! wizard writes.

use llamatron_document::Document;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;

use crate::testing::test_names::{EMPTY_SET, MADE_BY_THE_WIZARD, WIZARD_SONG};

/// A fixture by its name, and the function that builds it.
pub struct Fixture {
    pub name: &'static str,
    pub build: fn() -> Document,
}

/// Every fixture, for a test that walks them all.
pub const FIXTURES: [Fixture; 2] = [
    Fixture { name: EMPTY_SET, build: empty_set },
    Fixture { name: WIZARD_SONG, build: || wizard_song(arena_rock(), WIZARD_SEED) },
];

/// The seed of the wizard song the walk of every fixture makes.
const WIZARD_SEED: i64 = 1;

/// A set as the program opens one: a song of a main track playing a pattern of the root on each beat, in C major.
pub fn empty_set() -> Document {
    Document::new_set().expect("a new set")
}

/// A document holding only the song the wizard writes for a subgenre, left wholly to it, from a seed, and turned to it.
pub fn wizard_song(subgenre: &'static Subgenre, seed: i64) -> Document {
    let empty = Setlist::empty().expect("an empty set");
    let choices = WizardChoices::new(subgenre, seed);
    let set = make_song(&empty, &choices, MADE_BY_THE_WIZARD).expect("the set takes the made song");
    let mut document = Document::new(set, None);
    document.select_song(MADE_BY_THE_WIZARD);
    document
}

/// The arena rock subgenre, which the wizard's tests and the walk of every fixture have the wizard write.
pub fn arena_rock() -> &'static Subgenre {
    presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock")
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use llamatron_engine::realizer::TEST_SEED;

    use super::{Fixture, FIXTURES};
    use crate::testing::rendered::rendered_song;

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
}
