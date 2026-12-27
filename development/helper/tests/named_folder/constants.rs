// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names and values the tests of the helper's -C share.

/// The helper as this build made it.
pub(crate) const HELPER: &str = env!("CARGO_BIN_EXE_llamatron-helper");
/// The repository's top folder, two above this crate's, and the scratch folder each test makes its folders in.
pub(crate) const TOP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
pub(crate) const TESTS_FOLDER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../scratch/named_folder_tests"
);
/// The option naming the folder, and the codes the helper exits with when it is called wrongly and when a subcommand
/// fails.
pub(crate) const FOLDER_OPTION: &str = "-C";
pub(crate) const MISUSED: i32 = 2;
pub(crate) const FAILED: i32 = 1;
/// The subcommands tried.
pub(crate) const RECORD_WINDOW: &str = "record-window";
pub(crate) const COMPARE_WINDOW_RECORDS: &str = "compare-window-records";
pub(crate) const SHOW_SONG_CHANGES: &str = "show-song-changes";
/// What a record of the window contains: a test's descriptions, a tour's picture, and the log of its run of the tests.
pub(crate) const DESCRIPTIONS: &str = "descriptions";
pub(crate) const PICTURES: &str = "pictures";
pub(crate) const TEST_FILE: &str = "a_test.jsonl";
pub(crate) const TOUR_PICTURE: &str = "a_tour/a_stop.png";
pub(crate) const TESTS_LOG: &str = "tests.log";
pub(crate) const DESCRIBED: &str = "{\"title\":\"Arrange\"}\n";
pub(crate) const PICTURED: &[u8] = b"a picture";
/// Two records, by their paths inside the folder that contains them.
pub(crate) const BEFORE: &str = "before";
pub(crate) const AFTER: &str = "after";
/// A style of the song wizard with a record of its songs, and the record's file from the top folder.
pub(crate) const STYLE: &str = "arena rock";
pub(crate) const STYLE_RECORD: &str = "development/comparisons/wizard_songs/arena_rock.txt";
/// The folders the tests make, each test's own: the one a subcommand is named to work in, and the shell's elsewhere.
pub(crate) const COMPARED: &str = "compare";
pub(crate) const COMPARED_ELSEWHERE: &str = "compare_elsewhere";
pub(crate) const RECORDED: &str = "record";
pub(crate) const RECORDED_ELSEWHERE: &str = "record_elsewhere";
pub(crate) const SONGS_ELSEWHERE: &str = "songs_elsewhere";
pub(crate) const REFUSED: &str = "refused";
/// A folder no test makes.
pub(crate) const MISSING: &str = "no such folder";
