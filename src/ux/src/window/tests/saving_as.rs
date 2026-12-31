// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Saving the set by another name: it asks before it writes over a file, a copy of a protected set is not protected,
//! one that cannot be written changes nothing, a protected set's own file is known however its path is written, and
//! Save on every demo refuses the demo's own file.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::PROTECTED;
use llamatron_session::input::key::Key;
use llamatron_strings::text::files::{ERR_SET_PROTECTED, MSG_SAVE_SET_TITLE};
use llamatron_strings::{fill, named};
use llamatron_tests_sets::sets::every_demo;

use super::exporting::short_song_reader;
use super::set_page::{save_own_name, saved_path};
use crate::testing::constants::{TEST_SET, UNDO_KEY};
use crate::testing::{window_of, UiDescriptionReader};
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

/// The parent folder, as a path names it.
const PARENT_FOLDER: &str = "..";

/// Save, answered in its dialog with a path.
pub(super) fn save_as(reader: &mut UiDescriptionReader, path: &Path) {
    reader.send(choose(Command::Save));
    reader.choose_path(path);
}

/// That the save just asked for was refused, since the set's own file is protected, the dialog open for another name.
fn assert_refused_as_protected(reader: &UiDescriptionReader, what: &str) {
    let session = &reader.window().session;
    let name = session.document.file_name().unwrap_or_default();
    let refused = named(ERR_SET_PROTECTED, &[(fill::NAME, name.as_str().into())]);
    assert_eq!(session.status().text, refused, "{what}");
    assert_eq!(reader.subwindow_title(), Some(MSG_SAVE_SET_TITLE), "{what}");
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

/// Save on every demo in `examples/`, done on a copy of it, refuses the demo's own name, and writes nothing over it.
#[test]
fn save_on_every_demo_refuses_its_own_name() {
    let demos = every_demo();
    assert!(!demos.is_empty(), "the demos are found");
    for demo in demos {
        let file = copied_set(&demo, DEMO_SET);
        let mut reader = UiDescriptionReader::of(window_of(&file));
        save_own_name(&mut reader);
        assert_refused_as_protected(&reader, &demo.display().to_string());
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

/// A name typed without its suffix, where a set of that name is in the folder, asks about that set first: ESC writes
/// nothing and goes back to the dialog, and ENTER writes over it.
#[test]
fn a_name_typed_without_its_suffix_asks_before_it_writes_over_a_set() {
    let file = saved_path(TAKEN_SET);
    let older = "an older set's text";
    std::fs::write(&file, older).expect("the file writes");
    let typed = saved_path(TAKEN_NAME);
    let mut reader = short_song_reader();
    save_as(&mut reader, &typed);
    assert_eq!(reader.file_asked_about(), Some(TAKEN_SET));
    reader.press(Key::Escape);
    assert_eq!(text_of(&file), older, "ESC writes nothing");
    assert_eq!(reader.window().session.document.path(), None, "the set has no file yet");
    let typed = typed.display().to_string();
    assert_eq!(reader.box_text(), Some(typed.as_str()), "the dialog is as it was");

    reader.press(Key::Enter);
    reader.press(Key::Enter);
    assert_eq!(text_of(&file), reader.window().session.document.file_text());
    assert_eq!(reader.window().session.document.path(), Some(file.as_path()));
}

/// A protected set saved where it cannot be written says so, and the set is protected still, its file never written
/// over. Once a copy is saved it is not protected, and an undo of an edit made before it does not protect it again.
#[test]
fn a_copy_that_cannot_be_written_leaves_a_protected_set_protected() {
    let original = protected_set(PROTECTED_SET);
    let before = text_of(&original);
    let mut reader = UiDescriptionReader::of(window_of(&original));
    reader.send(choose(Command::InsertScene));
    save_as(&mut reader, &saved_path(IN_NO_FOLDER));
    assert!(reader.window().session.status().is_refusal, "it says so");
    assert_eq!(reader.subwindow_title(), Some(MSG_SAVE_SET_TITLE), "another name can be typed");
    reader.press(Key::Escape);
    save_own_name(&mut reader);
    assert_refused_as_protected(&reader, "the set is protected still");
    reader.press(Key::Escape);
    assert_eq!(text_of(&original), before, "the protected file is as it was");

    let copy = saved_path(COPY);
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&copy);
    save_as(&mut reader, &copy);
    reader.press(UNDO_KEY);
    save_own_name(&mut reader);
    assert!(!reader.is_subwindow_open(), "the copy is saved with no question");
    assert_eq!(text_of(&copy), reader.window().session.document.file_text());
    assert_eq!(text_of(&original), before, "the protected file is as it was");
}

/// A protected set opened by one path is known by another: saving to the same file, named through the folder over it,
/// is refused.
#[test]
fn a_protected_sets_own_file_is_refused_however_its_path_is_written() {
    let file = protected_set(REWRITTEN_PATH_SET);
    let before = text_of(&file);
    let folder = file.parent().expect("the file is in a folder");
    let name = folder.file_name().expect("the folder has a name");
    let another_way = folder.join(PARENT_FOLDER).join(name).join(REWRITTEN_PATH_SET);
    let mut reader = UiDescriptionReader::of(window_of(&another_way));
    save_as(&mut reader, &file);
    assert_refused_as_protected(&reader, "by another path");
    assert_eq!(text_of(&file), before, "the protected file is as it was");
}
