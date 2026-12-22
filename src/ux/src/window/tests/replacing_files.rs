// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A file written over by a save, an export or a change of the global settings: the older file stays whole until the
//! new one is written.

use std::path::{Path, PathBuf};

use llamatron_document::global_file::GlobalFile;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_strings::errors::ERR_CANT_SAVE_TITLE;
use llamatron_strings::synths::MSG_CHANNEL_LABEL;

use super::exporting::{empty_folder, export_into, files_in, short_song_reader};
use super::set_page::saved_path;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenPath, UiClickCount, UiUserInput};
use crate::window::tests::choose;

/// The files these tests write over, and the folder they export into.
mod test_names {
    pub(super) const SAVED_SET: &str = "saved_over.yml";
    pub(super) const UNSAVED_SET: &str = "not_saved_over.yml";
    pub(super) const GLOBAL_SETTINGS: &str = "settings_written_over.yml";
    pub(super) const EXPORT_FOLDER: &str = "written_over";
}
use test_names::{EXPORT_FOLDER, GLOBAL_SETTINGS, SAVED_SET, UNSAVED_SET};

/// What stands after a file's name in the name of what is written beside it before it takes its place.
const PARTIAL_SUFFIX: &str = ".part";
/// What stands after a file's name in the name of the second name these tests give it.
const SECOND_NAME_SUFFIX: &str = ".older";
/// The key that steps a value up.
const STEP_UP: char = ']';

/// A path beside a file, its name the file's with a suffix.
fn beside(file: &Path, suffix: &str) -> PathBuf {
    PathBuf::from(format!("{}{suffix}", file.display()))
}

/// A second name given to a file as it stands: where the file itself is emptied and written again, what is read by this
/// name changes too.
fn second_name(file: &Path) -> PathBuf {
    let name = beside(file, SECOND_NAME_SUFFIX);
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&name);
    std::fs::hard_link(file, &name).expect("the file is given a second name");
    name
}

/// What a file holds.
fn held_by(file: &Path) -> Vec<u8> {
    std::fs::read(file).expect("the file reads")
}

/// The window on a new set of one short song, saved as a file, then a scene put in.
fn edited_after_saving(name: &str) -> (UiDescriptionReader, PathBuf) {
    let file = saved_path(name);
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&file);
    let mut reader = short_song_reader();
    reader.send(choose(Command::SaveAs));
    let path = Some(file.display().to_string());
    reader.send(UiUserInput::Chosen(UiChosenPath { path }));
    reader.send(choose(Command::InsertScene));
    assert!(reader.window().session.document.is_dirty(), "the scene put in is unsaved");
    (reader, file)
}

/// A change over a file, made by an action: the older file, read by its second name, holds what it held, and the file
/// holds something else.
fn assert_replaces_whole(file: &Path, write_over: impl FnOnce()) {
    let older = second_name(file);
    let before = held_by(file);
    write_over();
    assert!(held_by(file) != before, "{} is written over", file.display());
    assert!(held_by(&older) == before, "the older {} stays whole", file.display());
    assert!(!beside(file, PARTIAL_SUFFIX).exists(), "nothing is left beside {}", file.display());
}

/// Save, an export and a change of the global settings each write the new file beside the older one and then put it in
/// its place, so that the older one is never empty or cut short.
#[test]
fn a_file_written_over_stays_whole_until_the_new_one_takes_its_place() {
    let (mut reader, set) = edited_after_saving(SAVED_SET);
    assert_replaces_whole(&set, || {
        reader.send(choose(Command::Save));
    });

    let kind = ExportKind::Multitrack;
    let folder = empty_folder(EXPORT_FOLDER, kind);
    export_into(&mut reader, kind, &folder);
    let name = files_in(&folder).into_iter().next().expect("the export is written");
    reader.send(choose(Command::InsertScene));
    assert_replaces_whole(&folder.join(name), || export_into(&mut reader, kind, &folder));

    let settings = saved_path(GLOBAL_SETTINGS);
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&settings);
    let global = GlobalFile::open(&settings).expect("the global settings open");
    let mut window = short_song_reader().into_window();
    window.session.document.use_global_file(global);
    let mut reader = UiDescriptionReader::of(window);
    reader.send(choose(Command::SetSettings));
    assert!(reader.click(MSG_CHANNEL_LABEL, UiClickCount::Single), "the page shows Channel");
    reader.press(Key::Character(STEP_UP));
    assert_replaces_whole(&settings, || {
        reader.press(Key::Character(STEP_UP));
    });
}

/// A save that cannot be written says so, and the file stays as it was, the set still unsaved. The place the new file
/// is written first is taken by a folder here, as a full disk refuses the writing.
#[test]
fn a_save_that_fails_leaves_the_file_as_it_was() {
    let (mut reader, set) = edited_after_saving(UNSAVED_SET);
    let before = held_by(&set);
    let in_the_way = beside(&set, PARTIAL_SUFFIX);
    std::fs::create_dir_all(&in_the_way).expect("the folder is made");
    reader.send(choose(Command::Save));
    std::fs::remove_dir(&in_the_way).expect("the folder is removed");
    assert_eq!(reader.subwindow_title(), Some(ERR_CANT_SAVE_TITLE));
    assert_eq!(held_by(&set), before, "the file stays as it was");
    assert!(reader.window().session.document.is_dirty(), "the set is still unsaved");
}
