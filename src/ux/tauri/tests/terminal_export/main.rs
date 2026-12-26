// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program run with `--to wav` as a person runs it in a terminal, opening no window: Ctrl+C cancels the export.

#![cfg(all(test, unix))]

mod constants;

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use llamatron_core::editing::listing::ListActionRequest;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_ux::testing::constants::{NEW_SONG, TEST_SET, WINDOW_TESTS_FOLDER};

use crate::constants::{FOLDER, INTERRUPT, SET, TO_WAV};

/// The program under test.
const PROGRAM: &str = env!("CARGO_BIN_EXE_llamatron");

/// An empty folder with a set of two songs in it, each of which takes seconds to export, and that set.
#[cfg(test)]
fn set_of_two_songs() -> (PathBuf, PathBuf) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(WINDOW_TESTS_FOLDER);
    let folder = folder.join(FOLDER);
    // The folder may not be there yet.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the folder is made");
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let song = document.current_song_name().to_string();
    document.change_set(|set| {
        let copy = ListActionRequest::Copy { name: &song, new: NEW_SONG };
        set.perform(SetSectionWords::SONGS, copy).expect("the song is copied");
    });
    let set = folder.join(SET);
    document.save(&set).expect("the set saves");
    (folder, set)
}

/// Ctrl+C while the second song is exported ends the program, which says that the export was cancelled and leaves no
/// part of that song's file; the first song's file stays. Its messages sent to a file have no progress in them.
#[test]
fn ctrl_c_cancels_the_song_being_exported_and_leaves_the_songs_before_it() {
    let (folder, set) = set_of_two_songs();
    let mut program = Command::new(PROGRAM)
        .arg(&set)
        .args(TO_WAV)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let mut lines = BufReader::new(program.stdout.take().expect("its output")).lines();
    let first = lines.next().expect("a line for the first song").expect("the line reads");
    let [kill, signal] = INTERRUPT;
    let sent = Command::new(kill).arg(signal).arg(program.id().to_string()).status();
    assert!(sent.is_ok_and(|sent| sent.success()), "Ctrl+C reaches the program");
    assert_eq!(lines.count(), 0, "no line for the second song");
    let mut said = String::new();
    program.stderr.take().expect("its messages").read_to_string(&mut said).expect("they read");
    let ended = program.wait().expect("the program ends");
    assert_eq!(ended.code(), Some(1), "it ends in order, refused: {said}");
    assert_eq!(said, "export cancelled\n");
    let files = std::fs::read_dir(&folder).expect("the folder reads").filter_map(Result::ok);
    let exported: Vec<PathBuf> =
        files.map(|file| file.path()).filter(|file| *file != set).collect();
    assert_eq!(exported.len(), 1, "the first song's file alone: {exported:?}");
    assert!(first.ends_with(&exported[0].display().to_string()), "{first}");
}
