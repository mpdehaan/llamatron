// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! While a dialog is open only its own keys work, with Silence, Help's F1, the color's and the type size's: no other
//! command's key or menu item reaches the page behind it, changes the set, or replaces the dialog.

use llamatron_model::commands::command::Command;
use llamatron_model::commands::menus::{Menu, MENU_BAR};
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{MSG_GROOVE_LABEL, MSG_SETTINGS_TAB};

use super::choose;
use crate::testing::constants::{JUMP_KEY, MANIPULATE_KEY, TEST_SCENE, TEST_TRACK, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

const COMMANDS_OVER_DIALOGS: [Command; 6] = [
    Command::Silence,
    Command::KeysList,
    Command::GlassColor,
    Command::LargerType,
    Command::SmallerType,
    Command::Back,
];
const INSERT_SCENE_KEY: Key = Key::Character('i');
const SILENCE_KEY: Key = Key::Control('t');
const GLASS_COLOR_KEY: Key = Key::Control('k');
const LARGER_TYPE_KEY: Key = Key::Control('+');

/// A dialog open over a page: how a person opens it, and the keys that answer it or close it.
struct UiDialogCase {
    open: fn() -> UiDescriptionReader,
    answering: &'static [Key],
}

/// A question, a dropdown, a picker opened as a dialog, and Help.
const DIALOGS: [UiDialogCase; 4] = [
    UiDialogCase { open: on_question, answering: &[Key::Enter] },
    UiDialogCase { open: on_dropdown, answering: &[Key::Enter, Key::Space] },
    UiDialogCase { open: on_picker, answering: &[Key::Enter, Key::Space] },
    UiDialogCase { open: on_help, answering: &[Key::F3] },
];

/// Arrange, a scene put in and another taken back so that both Undo and Redo have a step to take, then a question open
/// over it, whether to delete the scene.
fn on_question() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_SCENE, UiClickCount::Single);
    reader.press(INSERT_SCENE_KEY);
    reader.press(INSERT_SCENE_KEY);
    reader.press(UNDO_KEY);
    reader.click(TEST_SCENE, UiClickCount::Single);
    reader.press(Key::Backspace);
    assert!(reader.is_subwindow_open(), "Bksp asks first");
    reader
}

/// The settings over a scene's page, their Groove's choices dropped down.
fn on_dropdown() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.click(TEST_SCENE, UiClickCount::Double);
    reader.click(MSG_SETTINGS_TAB, UiClickCount::Single);
    reader.click(MSG_GROOVE_LABEL, UiClickCount::Single);
    assert!(reader.is_subwindow_open(), "a click drops the grooves down");
    reader
}

/// A pattern's page, the Manipulate picker open over it, listing its choices.
fn on_picker() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Single);
    reader.press(JUMP_KEY);
    reader.press(MANIPULATE_KEY);
    assert_eq!(reader.subwindow_title(), Some("Manipulate"), "M asks how to change the pattern");
    reader
}

/// Arrange, Help open over it.
fn on_help() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.press(Key::F1);
    assert!(reader.is_subwindow_open(), "F1 opens Help");
    reader
}

/// What a key behind a dialog could change: the dialog's title, the page, the mode, the set and what plays.
fn state(reader: &UiDescriptionReader) -> String {
    let window = reader.window();
    format!(
        "{} {:?} {:?} {:?} {} {}",
        reader.is_subwindow_open(),
        reader.subwindow_title(),
        window.page_address(),
        window.shown_mode(),
        window.session.document.revision(),
        window.is_playing()
    )
}

/// Over a question, a dropdown, a picker and Help, no key but those that answer the dialog or close it does anything to
/// what is behind it, nor asks the program for anything, and no menu item does.
#[test]
fn no_command_reaches_past_an_open_dialog() {
    for dialog in DIALOGS {
        let mut reader = (dialog.open)();
        let before = state(&reader);
        let is_waiting = |command: &Command| !COMMANDS_OVER_DIALOGS.contains(command);
        for command in Command::in_key_order().filter(is_waiting) {
            let mut keys = command_keys(command).to_vec();
            keys.retain(|key| !dialog.answering.contains(key));
            for key in keys {
                let asked = reader.press(key);
                assert!(asked.is_empty(), "{command:?} by {key:?} asks {asked:?}");
                assert_eq!(state(&reader), before, "{command:?} by {key:?}");
            }
        }
        for item in MENU_BAR.iter().flat_map(Menu::commands).filter(is_waiting) {
            let asked = reader.send(choose(item));
            assert!(asked.is_empty(), "the menu's {item:?} asks {asked:?}");
            assert_eq!(state(&reader), before, "the menu's {item:?}");
        }
    }
}

/// Space chooses in a dropdown over a scene's page, where it plays from the scene while none is open, and starts nothing:
/// the first groove after no groove, which the song has too.
#[test]
fn space_chooses_in_a_dropdown_and_plays_nothing_behind_it() {
    let mut reader = on_dropdown();
    let before = reader.value(MSG_GROOVE_LABEL).to_string();
    reader.press(Key::Down);
    reader.press(Key::Down);
    reader.press(Key::Space);
    assert_eq!(reader.subwindow_rows(), Vec::<String>::new(), "Space chooses");
    assert_ne!(reader.value(MSG_GROOVE_LABEL), before, "the groove chosen");
    assert!(!reader.window().is_playing(), "nothing plays");
    reader.press(Key::Escape);
    reader.press(Key::Space);
    assert!(reader.window().is_playing(), "with nothing open, Space plays the scene");
}

/// Over a question Ctrl+T silences what plays, Ctrl++ steps the type size and Ctrl+K the color, the question still open;
/// F1 closes it, and ESC refuses it.
#[test]
fn silence_the_type_size_the_color_and_f1_work_over_a_question() {
    let mut reader = on_question();
    reader.press(Key::Escape);
    assert!(!reader.is_subwindow_open(), "ESC refuses");
    reader.press(Key::Space);
    assert!(reader.window().is_playing(), "Space plays with nothing open");
    reader.press(Key::Backspace);
    let question = reader.subwindow_title().map(str::to_string);
    assert!(question.is_some(), "Bksp asks again");
    reader.press(SILENCE_KEY);
    assert!(!reader.window().is_playing(), "Ctrl+T silences");
    let type_size =
        |reader: &UiDescriptionReader| reader.top_bar().map(|bar| bar.type_size_percent);
    let before = type_size(&reader);
    reader.press(LARGER_TYPE_KEY);
    assert!(type_size(&reader) > before, "Ctrl++ makes the type larger");
    let color = |reader: &UiDescriptionReader| reader.top_bar().map(|bar| bar.glass_color);
    let before = color(&reader);
    reader.press(GLASS_COLOR_KEY);
    assert_ne!(color(&reader), before, "Ctrl+K changes the color");
    assert_eq!(reader.subwindow_title().map(str::to_string), question, "the question stays");
    reader.press(Key::F1);
    assert!(!reader.is_subwindow_open(), "F1 closes it");
}
