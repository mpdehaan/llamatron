// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an export asks before it writes over a file: an Ableton Live set that is in the folder already, in which a
//! person may have worked, is asked about the first time in a session (3691 A); every other kind is written over.

use std::path::{Path, PathBuf};

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_session::input::key::Key;
use llamatron_strings::text::messages::{MSG_EXPORT_IS_THERE, MSG_OVERWRITE_EXPORT_TITLE};
use llamatron_strings::{fill, named};

use super::exporting::{empty_folder, export_into, files_in, short_song_reader};
use crate::testing::UiDescriptionReader;

/// The folders these tests export into, one for each way an earlier export is met.
mod test_names {
    pub(super) const FIRST_FOLDER: &str = "over_first";
    pub(super) const SECOND_FOLDER: &str = "over_second";
    pub(super) const REFUSED_FOLDER: &str = "over_refused";
    pub(super) const UNASKED_FOLDER: &str = "over_unasked";
}
use test_names::{FIRST_FOLDER, REFUSED_FOLDER, SECOND_FOLDER, UNASKED_FOLDER};

/// What a person saved over an export while working on it.
const WORKED_ON: &[u8] = b"a person's own work";

/// A folder that holds one file, the Live set of the short song, a person's own work saved over it.
fn folder_with_live_set(way: &str) -> (PathBuf, PathBuf) {
    let folder = empty_folder(way, ExportKind::LiveSet);
    let mut reader = short_song_reader();
    export_into(&mut reader, ExportKind::LiveSet, &folder);
    assert!(!reader.is_subwindow_open(), "nothing is there yet, so nothing is asked");
    let name = files_in(&folder).into_iter().next().expect("the Live set is written");
    let file = folder.join(name);
    save_work(&file);
    (folder, file)
}

/// A person's own work saved over an export.
fn save_work(file: &Path) {
    std::fs::write(file, WORKED_ON).expect("the file writes");
}

/// Whether a file still holds a person's own work.
fn holds_work(file: &Path) -> bool {
    std::fs::read(file).expect("the file reads") == WORKED_ON
}

/// The dialog open asks whether to write over a file, naming it.
fn assert_asks_about(reader: &UiDescriptionReader, file: &Path) {
    assert_eq!(reader.subwindow_title(), Some(MSG_OVERWRITE_EXPORT_TITLE));
    let path = file.display().to_string();
    let line = named(MSG_EXPORT_IS_THERE, &[(fill::PATH, path.as_str().into())]);
    assert_eq!(reader.subwindow_rows(), [line]);
}

/// An export over a Live set asks first, and YES writes over it; exported over again in the same session it asks
/// nothing, while another Live set is asked about on its own.
#[test]
fn exporting_over_a_live_set_asks_the_first_time_in_a_session() {
    let kind = ExportKind::LiveSet;
    let (folder, file) = folder_with_live_set(FIRST_FOLDER);
    let (other_folder, other_file) = folder_with_live_set(SECOND_FOLDER);
    let mut reader = short_song_reader();
    export_into(&mut reader, kind, &folder);
    assert_asks_about(&reader, &file);
    assert!(holds_work(&file), "nothing is written before the answer");
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open() && !holds_work(&file), "YES writes over it");
    let said = &reader.window().session.status().text;
    assert!(said.contains(kind.word()), "the status says what was exported: {said}");
    save_work(&file);
    export_into(&mut reader, kind, &folder);
    assert!(!reader.is_subwindow_open() && !holds_work(&file), "asked once in a session");
    export_into(&mut reader, kind, &other_folder);
    assert_asks_about(&reader, &other_file);
}

/// ESC on the question writes nothing, and the next export over the same Live set asks again.
#[test]
fn esc_on_the_question_about_a_live_set_leaves_it_as_it_was() {
    let kind = ExportKind::LiveSet;
    let (folder, file) = folder_with_live_set(REFUSED_FOLDER);
    let mut reader = short_song_reader();
    let first_and_again = 2;
    for _ in 0..first_and_again {
        export_into(&mut reader, kind, &folder);
        assert_asks_about(&reader, &file);
        reader.press(Key::Escape);
        assert!(!reader.is_subwindow_open(), "ESC closes the question");
        assert!(holds_work(&file), "the file stays as it was");
    }
}

/// An export of any other kind is written over without a question.
#[test]
fn exporting_over_a_file_of_any_other_kind_asks_nothing() {
    for kind in ExportKind::ALL.into_iter().filter(|kind| *kind != ExportKind::LiveSet) {
        let folder = empty_folder(UNASKED_FOLDER, kind);
        export_into(&mut short_song_reader(), kind, &folder);
        let mut reader = short_song_reader();
        export_into(&mut reader, kind, &folder);
        assert!(!reader.is_subwindow_open(), "{kind:?} asks nothing");
        let said = &reader.window().session.status().text;
        assert!(said.contains(kind.word()), "{kind:?} is written again: {said}");
    }
}
