// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys that work everywhere, pressed as a person does: each Command key, which the menu bar takes, does what the
//! Ctrl or function key beside it does, and Ctrl+T silences.

use llamatron_document::global_file::GlobalFile;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_strings::messages::MSG_STARTED_NEW;

use super::choose;
use super::set_page::saved_path;
use crate::description::menu_bar::UiShortcut;
use crate::keys::key_names::key_of;
use crate::testing::constants::{TEST_SCENE, UNDO_KEY};
use crate::testing::{key_stroke, menu_items, test_window, UiDescriptionReader};
use crate::window::engine_request::{FileChoice, UiEngineRequest};
use crate::window::input::{UiChosenPath, UiClickCount, UiUserInput};

/// The keys that save, each with the file its test saves to.
const SAVE_KEYS: [(Key, &str); 2] =
    [(Key::Control('s'), "saved_by_ctrl_s.yml"), (Key::Command('s'), "saved_by_cmd_s.yml")];
/// The keys that open a set, and that import a MIDI file.
const OPEN_KEYS: [Key; 2] = [Key::Control('o'), Key::Command('o')];
const IMPORT_KEYS: [Key; 2] = [Key::Control('i'), Key::Command('i')];
/// The pairs of keys that undo and redo.
const UNDO_REDO_KEYS: [(Key, Key); 2] =
    [(UNDO_KEY, Key::Control('y')), (Key::Command('z'), Key::ShiftCommand('z'))];
/// The keys that open Help and close it.
const HELP_KEYS: [Key; 2] = [Key::F1, Key::ShiftCommand('/')];
/// The pairs of keys that make the type larger and smaller.
const TYPE_SIZE_PAIRS: [(Key, Key); 2] =
    [(Key::Control('+'), Key::Control('-')), (Key::Command('+'), Key::Command('-'))];
const NEW_SET_KEY: Key = Key::Command('n');
const QUIT_KEY: Key = Key::Command('q');
const SILENCE_KEY: Key = Key::Control('t');
/// The key that puts a scene in on Arrange.
const INSERT_SCENE_KEY: Key = Key::Character('i');

/// Put a scene in after the tests' scene.
fn insert_scene(reader: &mut UiDescriptionReader) {
    assert!(reader.click(TEST_SCENE, UiClickCount::Single));
    reader.press(INSERT_SCENE_KEY);
}

/// Every command with a Command key is reached by it: by an item of the menu bar with that shortcut, or by the page,
/// which takes the type size's.
#[test]
fn every_command_key_is_on_the_menu_bar_or_taken_by_the_page() {
    for (command, shortcut) in Command::in_key_order()
        .filter_map(|command| UiShortcut::of(command).map(|shortcut| (command, shortcut)))
    {
        let key = if shortcut.is_shifted { Key::ShiftCommand } else { Key::Command }(shortcut.key);
        let is_on_bar =
            menu_items().any(|item| item.command == command && item.shortcut == Some(shortcut));
        assert!(is_on_bar || key_of(&key_stroke(key)).is_some(), "{command:?} by {key:?}");
    }
}

/// Ctrl+S and Cmd+S write an edit to the set's file, which reads back the same.
#[test]
fn ctrl_s_and_cmd_s_write_the_set_to_its_file() {
    for (save, name) in SAVE_KEYS {
        let mut reader = UiDescriptionReader::new();
        reader.send(choose(Command::SaveAs));
        let file = saved_path(name);
        let path = Some(file.display().to_string());
        reader.send(UiUserInput::Chosen(UiChosenPath { path }));
        insert_scene(&mut reader);
        assert!(reader.window().session.document.is_dirty(), "the scene put in is unsaved");
        let asked = reader.press(save);
        assert!(asked.is_empty(), "{save:?} asks {asked:?}");
        assert!(!reader.window().session.document.is_dirty(), "{save:?} saves");
        let read = Document::open(&file).expect("the saved set opens");
        assert_eq!(read.file_text(), reader.window().session.document.file_text(), "{save:?}");
    }
}

/// Ctrl+O and Cmd+O ask the system's chooser for a set, and Ctrl+I and Cmd+I for a MIDI file.
#[test]
fn the_keys_of_open_and_import_midi_ask_the_systems_chooser() {
    let mut reader = UiDescriptionReader::new();
    for key in OPEN_KEYS {
        let asked = reader.press(key);
        assert!(
            matches!(asked[..], [UiEngineRequest::ChooseFile(FileChoice::Open { .. })]),
            "{key:?} asks {asked:?}"
        );
    }
    for key in IMPORT_KEYS {
        let asked = reader.press(key);
        assert!(
            matches!(asked[..], [UiEngineRequest::ChooseFile(FileChoice::Import { .. })]),
            "{key:?} asks {asked:?}"
        );
    }
}

/// Ctrl+Z and Cmd+Z take a scene put in back out, and Ctrl+Y and Shift+Cmd+Z put it in again.
#[test]
fn the_keys_of_undo_and_redo_take_an_edit_back_and_do_it_again() {
    for (undo, redo) in UNDO_REDO_KEYS {
        let mut reader = UiDescriptionReader::new();
        let before = reader.scene_names();
        insert_scene(&mut reader);
        let after = reader.scene_names();
        assert_ne!(after, before, "I puts a scene in");
        reader.press(undo);
        assert_eq!(reader.scene_names(), before, "{undo:?}");
        reader.press(redo);
        assert_eq!(reader.scene_names(), after, "{redo:?}");
    }
}

/// F1 and Shift+Cmd+/ open Help; F1 closes it.
#[test]
fn the_keys_of_help_open_it() {
    for key in HELP_KEYS {
        let mut reader = UiDescriptionReader::new();
        reader.press(key);
        assert!(reader.is_subwindow_open(), "{key:?} opens Help");
        reader.press(Key::F1);
        assert!(!reader.is_subwindow_open(), "F1 closes it");
    }
}

/// Ctrl++ and Cmd++ make the type larger, and Ctrl+- and Cmd+- make it as it was.
#[test]
fn the_keys_of_the_type_size_step_it() {
    let type_size =
        |reader: &UiDescriptionReader| reader.top_bar().map(|bar| bar.type_size_percent);
    for (larger, smaller) in TYPE_SIZE_PAIRS {
        let mut reader = UiDescriptionReader::new();
        let before = type_size(&reader);
        reader.press(larger);
        assert!(type_size(&reader) > before, "{larger:?}");
        reader.press(smaller);
        assert_eq!(type_size(&reader), before, "{smaller:?}");
    }
}

/// The type's size is remembered: a window opened after another, under the same global settings' file, has the size the
/// other's keys left; the change is no change of the set and no undo step.
#[test]
fn the_type_size_is_the_same_the_next_time_the_program_starts() {
    let file = saved_path("type_size_settings.yml");
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&file);
    let start = || {
        let mut window = test_window();
        let global = GlobalFile::open(&file).expect("the global settings open");
        window.session.document.use_global_file(global);
        UiDescriptionReader::of(window)
    };
    let type_size =
        |reader: &UiDescriptionReader| reader.top_bar().map(|bar| bar.type_size_percent);
    let mut sizes = Vec::new();
    for (larger, smaller) in TYPE_SIZE_PAIRS {
        for keys in [vec![larger, larger], vec![smaller]] {
            let mut reader = start();
            for key in keys {
                reader.press(key);
            }
            assert!(!reader.window().session.document.is_dirty(), "the set has no unsaved changes");
            let left = type_size(&reader);
            reader.press(UNDO_KEY);
            assert_eq!(type_size(&reader), left, "Undo leaves the type's size");
            assert_eq!(type_size(&start()), left, "the next window's type");
            sizes.push(left);
        }
    }
    let mut each_and_next = sizes.iter().zip(sizes.iter().skip(1));
    assert!(each_and_next.all(|(each, next)| each != next), "each step is saved: {sizes:?}");
}

/// With nothing unsaved, Cmd+N starts a new set, which has no file, and Cmd+Q quits.
#[test]
fn cmd_n_starts_a_new_set_and_cmd_q_quits() {
    let mut reader = UiDescriptionReader::new();
    reader.press(NEW_SET_KEY);
    assert_eq!(reader.window().session.document.path(), None, "the new set has no file");
    assert_eq!(reader.status().map(|status| status.text.as_str()), Some(MSG_STARTED_NEW));
    assert_eq!(reader.press(QUIT_KEY), [UiEngineRequest::Quit]);
}

/// Ctrl+T silences what Space plays on Arrange.
#[test]
fn ctrl_t_silences_what_plays() {
    let mut reader = UiDescriptionReader::new();
    reader.press(Key::Space);
    assert!(reader.window().is_playing(), "Space plays");
    reader.press(SILENCE_KEY);
    assert!(!reader.window().is_playing(), "Ctrl+T silences");
}
