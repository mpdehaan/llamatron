// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Save As: it asks before it writes over a file the system's chooser did not ask about, a copy of a protected set is
//! not protected, one that cannot be written changes nothing, a protected set's own file is known however its path is
//! written, and Save on every demo offers a copy.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::PROTECTED;
use llamatron_session::input::key::Key;
use llamatron_strings::errors::ERR_CANT_SAVE_TITLE;
use llamatron_strings::messages::{
    MSG_FILE_IS_THERE, MSG_OVERWRITE_FILE_TITLE, MSG_PROTECTED_TITLE,
};
use llamatron_strings::{fill, named};
use llamatron_tests::sets::every_demo;

use super::exporting::short_song_reader;
use super::set_page::saved_path;
use crate::testing::constants::{TEST_SET, UNDO_KEY};
use crate::testing::{window_of, UiDescriptionReader};
use crate::window::input::{UiChosenPath, UiUserInput};
use crate::window::tests::choose;

/// The files these tests save.
mod test_names {
    pub(super) const TAKEN_SET: &str = "taken_name.yml";
    /// The same name as a person types it, without the suffix.
    pub(super) const TAKEN_NAME: &str = "taken_name";
    pub(super) const PROTECTED_SET: &str = "protected_original.yml";
    pub(super) const REWRITTEN_PATH_SET: &str = "protected_by_another_path.yml";
    pub(super) const COPY: &str = "copy_of_protected.yml";
    pub(super) const IN_NO_FOLDER: &str = "protected_original.yml/copy.yml";
    pub(super) const DEMO_SET: &str = "a_demo.yml";
}
use test_names::{
    COPY, DEMO_SET, IN_NO_FOLDER, PROTECTED_SET, REWRITTEN_PATH_SET, TAKEN_NAME, TAKEN_SET,
};

/// The key that saves the set.
const SAVE_KEY: Key = Key::Control('s');

/// The parent folder, as a path names it.
const PARENT_FOLDER: &str = "..";

/// Save As, answered in the system's chooser with a path.
pub(super) fn save_as(reader: &mut UiDescriptionReader, path: &Path) {
    reader.send(choose(Command::SaveAs));
    reader.send(UiUserInput::Chosen(UiChosenPath { path: Some(path.display().to_string()) }));
}

/// What a file holds, as text.
fn text_of(file: &Path) -> String {
    std::fs::read_to_string(file).expect("the file reads")
}

/// A copy of a set, in a file of the test's own.
fn copied_set(set: &Path, name: &str) -> PathBuf {
    let file = saved_path(name);
    std::fs::write(&file, text_of(set)).expect("the file writes");
    file
}

/// Ctrl+S on every demo in `examples/`, pressed on a copy of it, asks to save a copy, and writes nothing over it.
#[test]
fn ctrl_s_on_every_demo_offers_a_copy() {
    let demos = every_demo();
    assert!(!demos.is_empty(), "the demos are found");
    for demo in demos {
        let file = copied_set(&demo, DEMO_SET);
        let mut reader = UiDescriptionReader::of(window_of(&file));
        reader.press(SAVE_KEY);
        assert_eq!(reader.subwindow_title(), Some(MSG_PROTECTED_TITLE), "{}", demo.display());
        assert_eq!(text_of(&file), text_of(&demo), "{} is as it was", demo.display());
    }
}

/// A copy of the tests' set, protected as the examples are, in a file of the test's own.
fn protected_set(name: &str) -> PathBuf {
    let file = copied_set(Path::new(TEST_SET), name);
    let opened = Document::open(&file).expect("the set opens");
    assert!(opened.setlist().get(&PROTECTED), "the tests' set is protected");
    file
}

/// A name typed without its suffix, where a set of that name is in the folder: the system's chooser finds no file of
/// the typed name and asks nothing, so the window asks; ESC writes nothing, and ENTER writes over it.
#[test]
fn a_name_typed_without_its_suffix_asks_before_it_writes_over_a_set() {
    let file = saved_path(TAKEN_SET);
    let older = "an older set's text";
    std::fs::write(&file, older).expect("the file writes");
    let typed = saved_path(TAKEN_NAME);
    let mut reader = short_song_reader();
    save_as(&mut reader, &typed);
    assert_eq!(reader.subwindow_title(), Some(MSG_OVERWRITE_FILE_TITLE));
    let path = file.display().to_string();
    let line = named(MSG_FILE_IS_THERE, &[(fill::PATH, path.as_str().into())]);
    assert_eq!(reader.subwindow_rows(), [line]);
    reader.press(Key::Escape);
    assert_eq!(text_of(&file), older, "ESC writes nothing");
    assert_eq!(reader.window().session.document.path(), None, "the set has no file yet");

    save_as(&mut reader, &typed);
    reader.press(Key::Enter);
    assert_eq!(text_of(&file), reader.window().session.document.file_text());
    assert_eq!(reader.window().session.document.path(), Some(file.as_path()));
}

/// A file the system's chooser named whole was asked about there, and is written over with no second question.
#[test]
fn a_file_the_chooser_asked_about_is_written_over_with_no_second_question() {
    let file = saved_path(COPY);
    std::fs::write(&file, "").expect("the file writes");
    let mut reader = short_song_reader();
    save_as(&mut reader, &file);
    assert!(!reader.is_subwindow_open(), "nothing is asked again");
    assert_eq!(text_of(&file), reader.window().session.document.file_text());
}

/// Save As of a protected set where it cannot be written says so, and the set is protected still: Save asks to save a
/// copy, and never writes over the file. Once a copy is saved it is not protected, and an undo of an edit made before it
/// does not protect it again.
#[test]
fn a_save_as_that_fails_leaves_a_protected_set_protected() {
    let original = protected_set(PROTECTED_SET);
    let before = text_of(&original);
    let mut reader = UiDescriptionReader::of(window_of(&original));
    reader.send(choose(Command::InsertScene));
    save_as(&mut reader, &saved_path(IN_NO_FOLDER));
    assert_eq!(reader.subwindow_title(), Some(ERR_CANT_SAVE_TITLE));
    reader.press(Key::Escape);
    reader.send(choose(Command::Save));
    assert_eq!(reader.subwindow_title(), Some(MSG_PROTECTED_TITLE), "Save asks first");
    reader.press(Key::Escape);
    assert_eq!(text_of(&original), before, "the protected file is as it was");

    let copy = saved_path(COPY);
    save_as(&mut reader, &copy);
    reader.press(UNDO_KEY);
    reader.send(choose(Command::Save));
    assert!(!reader.is_subwindow_open(), "the copy is saved with no question");
    assert_eq!(text_of(&copy), reader.window().session.document.file_text());
    assert_eq!(text_of(&original), before, "the protected file is as it was");
}

/// A protected set opened by one path is known by another: Save As onto the same file, named through the folder over
/// it, is refused.
#[test]
fn a_protected_sets_own_file_is_refused_however_its_path_is_written() {
    let file = protected_set(REWRITTEN_PATH_SET);
    let before = text_of(&file);
    let folder = file.parent().expect("the file is in a folder");
    let name = folder.file_name().expect("the folder has a name");
    let another_way = folder.join(PARENT_FOLDER).join(name).join(REWRITTEN_PATH_SET);
    let mut reader = UiDescriptionReader::of(window_of(&another_way));
    save_as(&mut reader, &file);
    assert_eq!(reader.subwindow_title(), Some(MSG_PROTECTED_TITLE));
    assert_eq!(text_of(&file), before, "the protected file is as it was");
}
