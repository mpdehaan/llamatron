// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Import MIDI, as the text UI's dialog had it: the top bar's button, the File menu's item or Ctrl+I asks the system's
//! chooser for a MIDI file, and a file dropped on the window needs no chooser; a file that is not MIDI is refused under
//! its title; the dialog shows what the file contains above its choices and what they make below them, `[` and `]`
//! stepping a choice, Space flipping a switch, ENTER typing the song's name in its box and listing the choices of a
//! field that has them, which a click on the field lists too; Import adds the song, makes it current and says what it
//! made, and Cancel or ESC adds nothing.

use std::path::{Path, PathBuf};

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::command::Command;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_session::input::key::Key;
use llamatron_strings::errors::ERR_CANT_IMPORT_TITLE;
use llamatron_strings::importing::{
    MSG_IMPORTED_TITLE, MSG_IMPORT_AS_TRACKS, MSG_IMPORT_CHORDS, MSG_IMPORT_FOUND,
    MSG_IMPORT_LONGEST, MSG_IMPORT_MAKES, MSG_IMPORT_SONG_NAME, MSG_IMPORT_TITLE,
};
use llamatron_strings::text::window::ActionTitle;

use crate::description::page::UiPageDescription;
use crate::testing::constants::{IMPORT_FOLDER, TEST_SET, UNDO_KEY, WINDOW_TESTS_FOLDER};
use crate::testing::{menu_items, test_window, UiDescriptionReader};
use crate::window::engine_request::{FileChoice, UiEngineRequest};
use crate::window::input::{UiChosenPath, UiClickCount, UiDroppedFile, UiUserInput};
use crate::window::tests::choose;

/// The keys that step a choice down and up.
pub(super) const STEP_DOWN: Key = Key::Character('[');
pub(super) const STEP_UP: Key = Key::Character(']');
/// The key that imports a MIDI file wherever the cursor is.
const IMPORT_MIDI_KEY: Key = Key::Control('i');
/// A MIDI file's extension as some programs write it.
const EXTENSION_IN_CAPITALS: &str = "MID";
/// The most keys a test presses to reach a field.
const MOST_PRESSES: usize = 20;
/// A song's name typed in the dialog.
const TYPED_NAME: &str = "imported tune";

/// The tests' set's current song exported as a General MIDI file into a folder of the test's own.
fn midi_file(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(WINDOW_TESTS_FOLDER)
        .join(IMPORT_FOLDER)
        .join(test);
    // The folder may not be there yet.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the test's folder is made");
    let window = test_window();
    let progress = ExportProgress::default();
    ExportKind::GeneralMidi
        .write(&window.session.document, &folder, &progress)
        .expect("the song exports")
}

/// A path chosen in the system's chooser.
pub(super) fn chosen(path: &Path) -> UiUserInput {
    UiUserInput::Chosen(UiChosenPath { path: Some(path.display().to_string()) })
}

/// A file dropped on the window.
fn dropped(path: &Path) -> UiUserInput {
    UiUserInput::Dropped(UiDroppedFile { path: path.display().to_string() })
}

/// Whether the window asked the system's chooser for a MIDI file.
fn asks_for_midi_file(asked: &[UiEngineRequest]) -> bool {
    matches!(asked, [UiEngineRequest::ChooseFile(FileChoice::Import { .. })])
}

/// The words a line of a text starts with, before its first number.
fn lead(text: &str) -> &str {
    text.split('{').next().unwrap_or_default()
}

/// The Import MIDI dialog open on the tests' set's song exported as MIDI, by the top bar's button.
pub(super) fn import_dialog(test: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    open_import(&mut reader, test);
    reader
}

/// The same dialog opened over whatever a window shows.
pub(super) fn open_import(reader: &mut UiDescriptionReader, test: &str) {
    reader.send(choose(Command::ImportMidi));
    reader.send(chosen(&midi_file(test)));
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORT_TITLE), "the dialog opens");
}

/// Down pressed until the dialog's cursor is on a field.
pub(super) fn move_to_field(reader: &mut UiDescriptionReader, label: &str) {
    for _ in 0..MOST_PRESSES {
        if reader.is_dialog_cursor_on(label) {
            return;
        }
        reader.press(Key::Down);
    }
    panic!("the cursor never reaches {label}");
}

/// The lines round the choices, the first saying what the file holds, which no choice changes, then what they make.
fn remarks(reader: &UiDescriptionReader) -> Vec<String> {
    reader.dialog_lines()
}

/// The names of the set's songs.
fn song_names(reader: &UiDescriptionReader) -> Vec<String> {
    let setlist = reader.window().session.document.setlist();
    setlist.song_names().into_iter().map(str::to_string).collect()
}

/// The top bar's Import MIDI button, before Open, asks the system's chooser for a file of MIDI's extensions.
#[test]
fn the_top_bars_import_midi_button_asks_the_chooser_for_a_midi_file() {
    let mut reader = UiDescriptionReader::new();
    let set_buttons = &reader.top_bar().expect("the top bar is shown").set_buttons;
    let titles: Vec<&str> = set_buttons.iter().map(|button| button.title.as_str()).collect();
    let open = titles.iter().position(|title| *title == ActionTitle::OPEN);
    let before_open = open.and_then(|at| at.checked_sub(1));
    assert_eq!(before_open.and_then(|at| titles.get(at)), Some(&ActionTitle::IMPORT_MIDI));
    let button = set_buttons.iter().find(|button| button.title == ActionTitle::IMPORT_MIDI);
    let action = button.expect("the button is shown").action;
    assert!(asks_for_midi_file(&reader.send(choose(action))));
}

/// The File menu's Import MIDI item asks the system's chooser for a MIDI file too.
#[test]
fn the_file_menus_import_midi_item_asks_the_chooser_for_a_midi_file() {
    let mut reader = UiDescriptionReader::new();
    let item = menu_items().find(|item| item.title == ActionTitle::IMPORT_MIDI);
    let item = item.expect("File offers it");
    assert!(asks_for_midi_file(&reader.send(item.chosen())));
}

/// Ctrl+I, a key that works everywhere, asks the system's chooser for a MIDI file from Arrange and from another page.
#[test]
fn ctrl_i_asks_the_chooser_for_a_midi_file_from_arrange_and_from_another_page() {
    let mut reader = UiDescriptionReader::new();
    assert!(
        matches!(reader.page(), Some(UiPageDescription::Arrange(_))),
        "the window opens on Arrange"
    );
    assert!(asks_for_midi_file(&reader.press(IMPORT_MIDI_KEY)), "from Arrange");
    reader.send(choose(Command::SetSettings));
    assert!(
        matches!(reader.page(), Some(UiPageDescription::Details(_))),
        "the set's page is shown"
    );
    assert!(asks_for_midi_file(&reader.press(IMPORT_MIDI_KEY)), "from the set's page");
}

/// A MIDI file dropped on the window opens the dialog on it, as one chosen does, its extension in capitals or not, with
/// a dialog open or not; the set stays open, and Import adds the song.
#[test]
fn a_midi_file_dropped_on_the_window_opens_the_dialog_on_it() {
    let (test, test_in_capitals, test_chosen) = ("dropped", "dropped_capitals", "dropped_chosen");
    let small = midi_file(test);
    let written = midi_file(test_in_capitals);
    let capitals = written.with_extension(EXTENSION_IN_CAPITALS);
    std::fs::rename(&written, &capitals).expect("the file takes its new name");
    let asked = import_dialog(test_chosen);
    let name = asked.dialog_field(MSG_IMPORT_SONG_NAME).cloned();
    for (path, is_help_open) in [(&small, false), (&capitals, true)] {
        let mut reader = UiDescriptionReader::new();
        if is_help_open {
            reader.press(Key::F1);
        }
        let songs = song_names(&reader);
        reader.send(dropped(path));
        assert_eq!(reader.subwindow_title(), Some(MSG_IMPORT_TITLE), "{path:?} opens the dialog");
        assert_eq!(reader.dialog_field(MSG_IMPORT_SONG_NAME).cloned(), name, "named by the file");
        reader.send(choose(Command::Yes));
        assert_eq!(song_names(&reader).len(), songs.len() + 1, "Import adds its song to the set");
    }
}

/// A file dropped whose name says it is MIDI and which is not is refused under the import's title, the set as it was.
#[test]
fn a_dropped_file_that_is_not_midi_is_refused_under_the_imports_title() {
    let test = "dropped_text";
    let file = midi_file(test);
    std::fs::write(&file, TYPED_NAME).expect("the file is written over");
    let mut reader = UiDescriptionReader::new();
    let songs = song_names(&reader);
    reader.send(dropped(&file));
    assert_eq!(reader.subwindow_title(), Some(ERR_CANT_IMPORT_TITLE));
    assert_eq!(song_names(&reader), songs, "no song is added");
}

/// A file that is not MIDI is refused under its title, and no song is added.
#[test]
fn a_file_that_is_not_midi_is_refused_under_its_title() {
    let mut reader = UiDescriptionReader::new();
    let songs = song_names(&reader);
    reader.send(choose(Command::ImportMidi));
    reader.send(chosen(Path::new(TEST_SET)));
    assert_eq!(reader.subwindow_title(), Some(ERR_CANT_IMPORT_TITLE));
    assert_eq!(song_names(&reader), songs, "no song is added");
}

/// The dialog shows what the file holds above its choices and what they make below them, its cursor on the song's name,
/// which is the file's name made unique among the set's songs.
#[test]
fn the_dialog_shows_what_the_file_holds_and_what_the_choices_make() {
    let test = "shows";
    let reader = import_dialog(test);
    let lines = reader.dialog_lines();
    let found = lead(MSG_IMPORT_FOUND);
    assert!(lines.first().is_some_and(|line| line.starts_with(found)), "{lines:?}");
    let makes = lead(MSG_IMPORT_MAKES);
    assert!(lines.iter().any(|line| line.starts_with(makes)), "{lines:?}");
    assert!(reader.is_dialog_cursor_on(MSG_IMPORT_SONG_NAME));
    let name = reader.dialog_field(MSG_IMPORT_SONG_NAME).expect("the name is shown");
    assert!(!song_names(&reader).contains(&name.value_text), "the name is not taken");
}

/// The line of what the file holds is drawn dim, as the text UI drew it, and the line of what the choices make is not.
#[test]
fn what_the_file_holds_is_drawn_dim_and_what_the_choices_make_is_not() {
    let test = "dim";
    let reader = import_dialog(test);
    let dim = reader.dialog_dim_lines();
    let (found, makes) = (lead(MSG_IMPORT_FOUND), lead(MSG_IMPORT_MAKES));
    assert!(dim.iter().any(|line| line.starts_with(found)), "{dim:?}");
    assert!(!dim.iter().any(|line| line.starts_with(makes)), "{dim:?}");
}

/// `[` on Longest pattern steps it to a shorter one, the line of what the choices make following it, and `]` steps it
/// back.
#[test]
fn stepping_the_longest_pattern_changes_what_the_import_makes() {
    let test = "longest";
    let mut reader = import_dialog(test);
    move_to_field(&mut reader, MSG_IMPORT_LONGEST);
    let (value, makes) = (reader.dialog_field(MSG_IMPORT_LONGEST).cloned(), remarks(&reader));
    reader.press(STEP_DOWN);
    assert_ne!(reader.dialog_field(MSG_IMPORT_LONGEST).cloned(), value, "the choice steps");
    assert_ne!(remarks(&reader), makes, "what the import makes follows it");
    reader.press(STEP_UP);
    assert_eq!(reader.dialog_field(MSG_IMPORT_LONGEST).cloned(), value, "] steps it back up");
}

/// Space on Chords brings chords in as extra tracks, which the line of what the choices make counts.
#[test]
fn chords_off_brings_chords_in_as_extra_tracks() {
    let test = "chords";
    let mut reader = import_dialog(test);
    move_to_field(&mut reader, MSG_IMPORT_CHORDS);
    let makes = remarks(&reader);
    reader.press(Key::Space);
    let chords = reader.dialog_field(MSG_IMPORT_CHORDS).map(|field| field.value_text.as_str());
    assert_eq!(chords, Some(MSG_IMPORT_AS_TRACKS));
    assert_ne!(remarks(&reader), makes, "the extra tracks are counted");
}

/// ENTER on a field of choices opens the list of them over the dialog, the cursor on the current one, as on a page: Down
/// and ENTER take the next, a click on a row takes that one, and ESC closes the list alone, the field as it was. A double
/// click on the field opens the list too, and Undo with the list open changes nothing.
#[test]
fn enter_on_a_field_of_choices_opens_its_list_and_a_choice_is_taken_by_enter_or_a_click() {
    let test = "choices";
    let mut reader = import_dialog(test);
    let value = |reader: &UiDescriptionReader| {
        reader.dialog_field(MSG_IMPORT_LONGEST).map(|field| field.value_text.clone())
    };
    move_to_field(&mut reader, MSG_IMPORT_LONGEST);
    let first = value(&reader);
    reader.press(Key::Enter);
    let offered = reader.subwindow_rows();
    assert!(offered.len() > 1, "the choices are listed: {offered:?}");
    assert_eq!(reader.list_cursor(), first, "the list opens on the current choice");
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORT_TITLE), "the dialog is under the list");
    reader.press(Key::Down);
    let next = reader.list_cursor();
    assert_ne!(next, first);
    reader.press(UNDO_KEY);
    assert_eq!(reader.list_cursor(), next, "Undo leaves the list as it is");
    reader.press(Key::Enter);
    assert_eq!((value(&reader), reader.subwindow_rows()), (next.clone(), Vec::new()));
    assert!(reader.is_dialog_cursor_on(MSG_IMPORT_LONGEST), "the keys are on the field again");
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader), first, "Undo puts the choice back");
    assert!(reader.click_dialog_field(MSG_IMPORT_LONGEST, UiClickCount::Double));
    assert_eq!(reader.subwindow_rows(), offered, "a double click opens the list");
    reader.press(Key::Down);
    reader.press(Key::Escape);
    assert_eq!((value(&reader), reader.subwindow_rows()), (first, Vec::new()), "ESC refuses");
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORT_TITLE), "and leaves the dialog open");
    reader.press(Key::Enter);
    assert!(next.as_deref().is_some_and(|next| reader.click_subwindow_row(next)));
    assert_eq!(value(&reader), next, "a click takes a row");
}

/// ENTER on Song name opens its box, and the name typed there and taken with ENTER is the song's.
#[test]
fn the_songs_name_is_typed_in_its_box() {
    let test = "name";
    let mut reader = import_dialog(test);
    reader.press(Key::Enter);
    assert!(reader.type_in_box(TYPED_NAME), "ENTER opens the name's box");
    reader.press(Key::Enter);
    let name = reader.dialog_field(MSG_IMPORT_SONG_NAME).map(|field| field.value_text.as_str());
    assert_eq!(name, Some(TYPED_NAME));
}

/// Import adds the song, makes it current, shows Arrange and says what it made, as one step of the set's history.
#[test]
fn import_adds_the_song_makes_it_current_and_says_what_it_made() {
    let test = "import";
    let mut reader = import_dialog(test);
    let name = reader.dialog_field(MSG_IMPORT_SONG_NAME).expect("the name").value_text.clone();
    let songs = song_names(&reader);
    for _ in 0..MOST_PRESSES {
        reader.press(Key::Down);
    }
    reader.press(Key::Enter);
    assert!(song_names(&reader).contains(&name), "the song is added");
    assert_eq!(song_names(&reader).len(), songs.len() + 1);
    assert_eq!(reader.window().session.document.current_song_name(), name, "and made current");
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))), "Arrange is shown");
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORTED_TITLE), "the import says what it made");
    reader.press(Key::Escape);
    reader.press(UNDO_KEY);
    assert_eq!(song_names(&reader), songs, "one undo takes the song away");
}

/// Cancel adds nothing and closes the dialog.
#[test]
fn cancel_adds_nothing() {
    let test = "cancel";
    let mut reader = import_dialog(test);
    let songs = song_names(&reader);
    for _ in 0..MOST_PRESSES {
        reader.press(Key::Down);
    }
    reader.press(Key::Right);
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_title(), None, "the dialog closes");
    assert_eq!(song_names(&reader), songs, "no song is added");
}

/// ESC closes the name's box first, then the dialog, adding nothing.
#[test]
fn esc_closes_the_box_then_the_dialog_adding_nothing() {
    let test = "escape";
    let mut reader = import_dialog(test);
    let songs = song_names(&reader);
    reader.press(Key::Enter);
    reader.press(Key::Escape);
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORT_TITLE), "ESC closes the box alone");
    reader.press(Key::Escape);
    assert_eq!(reader.subwindow_title(), None, "then the dialog");
    assert_eq!(song_names(&reader), songs, "no song is added");
}

/// A click puts the cursor on a field and opens the list of one with choices, as on a page; the second click of two
/// leaves the list open, and a click on another field closes it alone. A double click on Song name opens its box.
#[test]
fn a_click_opens_the_list_of_a_field_of_choices_and_a_double_click_the_songs_name() {
    let test = "clicks";
    let mut reader = import_dialog(test);
    assert!(reader.click_dialog_field(MSG_IMPORT_LONGEST, UiClickCount::Single));
    assert!(reader.is_dialog_cursor_on(MSG_IMPORT_LONGEST));
    let offered = reader.subwindow_rows();
    assert!(offered.len() > 1, "the choices are listed: {offered:?}");
    assert!(reader.click_dialog_field(MSG_IMPORT_LONGEST, UiClickCount::Double));
    assert_eq!(reader.subwindow_rows(), offered, "the second click leaves the list open");
    assert!(reader.click_dialog_field(MSG_IMPORT_CHORDS, UiClickCount::Single));
    assert!(reader.subwindow_rows().is_empty(), "a click beside the list closes it");
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORT_TITLE), "and leaves the dialog");
    assert!(reader.click_dialog_field(MSG_IMPORT_SONG_NAME, UiClickCount::Double));
    assert!(reader.type_in_box(TYPED_NAME), "the double click opens the name's box");
}

/// Bksp on a choice gives it back its default, and changes nothing of the set under the dialog.
#[test]
fn backspace_clears_a_choice_and_leaves_the_set_alone() {
    let test = "clear";
    let mut reader = import_dialog(test);
    move_to_field(&mut reader, MSG_IMPORT_LONGEST);
    let value = reader.dialog_field(MSG_IMPORT_LONGEST).cloned();
    let set = reader.window().session.document.file_text();
    reader.press(STEP_UP);
    reader.press(Key::Backspace);
    assert_eq!(reader.dialog_field(MSG_IMPORT_LONGEST).cloned(), value, "the default is back");
    assert_eq!(reader.window().session.document.file_text(), set, "the set is as it was");
}
