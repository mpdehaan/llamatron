// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's page: its Set and Song tabs, the current song chosen and added on its Song tab, its Description there,
//! Arrange's gear and the top bar's song opening it there, and Save under its Set tab, saving to a file and reading back
//! the same.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::SET_EXTENSIONS;
use llamatron_model::file::file_job::SET_FILES;
use llamatron_model::objects::song;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{
    MSG_ACTIVE_SONG_LABEL, MSG_DESCRIPTION_LABEL, MSG_NAME_LABEL, MSG_SET_TAB, MSG_SONG_TAB,
};
use llamatron_strings::messages::{
    MSG_CONVERTED, MSG_FILE_UNCHANGED, MSG_NEW_SONG_PROMPT, MSG_SAVED, MSG_STARTED_NEW,
};
use llamatron_strings::text::files::{ERR_SET_PROTECTED, MSG_QUIT_TITLE, MSG_SAVE_SET_TITLE};
use llamatron_strings::text::window::MSG_WINDOW_NEW_SONG_ROW;
use llamatron_strings::{fill, named};

use crate::description::details::UiFieldControl;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{
    DIM_SAVE_FILE, GIVEN_UP_QUIT_FILE, NEW_SET_FILE, NEW_SONG, UNDO_KEY, WINDOW_TESTS_FOLDER,
};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::{UiClickCount, UiUserInput};
use crate::window::tests::choose;
use crate::window::UiWindow;

/// The reader on the set's page's Song tab, as Arrange's gear opens it.
fn on_song_tab() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_place(&Focus::Corner, UiClickCount::Single), "Arrange shows its gear");
    reader
}

/// Open the Song tab's choice of the current song, by a click on it.
fn open_song_choice(reader: &mut UiDescriptionReader) {
    let field = reader.field_place(None, MSG_ACTIVE_SONG_LABEL);
    assert!(
        reader.click_place(&field, UiClickCount::Single),
        "the Song tab shows its choice of songs"
    );
}

/// The set's page closed by the top bar's gear while the keys are on its Save button gives the keys to the page now
/// shown, Arrange showing its cursor, as closing any page does.
#[test]
fn closing_the_sets_page_from_its_buttons_gives_the_keys_to_the_page_shown() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SetSettings));
    assert!(
        reader.click(MSG_SET_TAB, UiClickCount::Single),
        "the Set tab, whose buttons Save stands among"
    );
    let on_buttons = |reader: &UiDescriptionReader| {
        reader.details().is_some_and(|details| details.button_cursor.is_some())
    };
    let most_downs = 50;
    for _ in 0..most_downs {
        if !on_buttons(&reader) {
            reader.press(Key::Down);
        }
    }
    assert!(on_buttons(&reader), "Down reaches the set's buttons");
    reader.send(choose(Command::SetSettings));
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))));
    assert!(reader.cursor().is_some(), "Arrange shows its cursor, the keys on it");
}

/// Arrange's gear and the top bar's song each open the set's page on its Song tab: the choice of the current song,
/// then its name, then its settings, every one the song's own page showed.
#[test]
fn the_gear_and_the_top_bars_song_open_the_sets_page_on_its_song_tab() {
    let mut reader = on_song_tab();
    let current = test_window().session.document.current_song_name().to_string();
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB));
    assert_eq!(reader.value(MSG_ACTIVE_SONG_LABEL), Some(current.as_str()));
    assert_eq!(reader.value(MSG_NAME_LABEL), Some(current.as_str()));
    reader.press(Key::Escape);
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))));
    reader.send(choose(Command::SongSettings));
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB));
}

/// The Song tab's Description stands right after its Name, an area of several lines: the lines typed into the box ENTER
/// opens are stored on the current song and shown whole, and one undo takes them back.
#[test]
fn the_song_tabs_description_follows_its_name_and_takes_several_lines() {
    let mut reader = on_song_tab();
    let fields = reader.details().into_iter().flat_map(|page| page.fields());
    let labels: Vec<&str> = fields.map(|field| field.label.as_str()).collect();
    let name = labels.iter().position(|label| *label == MSG_NAME_LABEL).expect("Name is shown");
    assert_eq!(labels.get(name + 1), Some(&MSG_DESCRIPTION_LABEL), "{labels:?}");
    let control = reader.field(MSG_DESCRIPTION_LABEL).map(|field| field.control.clone());
    assert!(matches!(control, Some(UiFieldControl::TextArea(_))), "drawn as {control:?}");
    assert!(reader.move_to(MSG_DESCRIPTION_LABEL));
    reader.press(Key::Enter);
    assert!(reader.type_in_box(SONG_LINES), "ENTER opens the box");
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_DESCRIPTION_LABEL), Some(SONG_LINES), "shown whole");
    assert_eq!(song_description(&reader).as_deref(), Some(SONG_LINES), "stored on the song");
    reader.press(UNDO_KEY);
    assert_eq!(song_description(&reader), None, "one undo takes the lines back");
}

/// Two lines typed into a song's Description.
const SONG_LINES: &str = "A song for the walk.\nIts second line.";

/// The current song's own Description.
fn song_description(reader: &UiDescriptionReader) -> Option<String> {
    reader.window().session.document.song().own(&song::DESCRIPTION)
}

/// The Song tab's choice lists the set's songs by name, then "+ New Song", which asks the new song's name in a box on
/// the glass, OK adding it and making it current, the page staying on its Song tab; a song chosen there is made
/// current the same way.
#[test]
fn the_song_tabs_choice_makes_a_song_current_and_its_last_row_adds_one_by_the_name_asked() {
    let mut reader = on_song_tab();
    let songs = songs_by_name(test_window().session.document.setlist());
    open_song_choice(&mut reader);
    let listed = reader.subwindow_rows();
    assert_eq!(listed, [songs.clone(), vec![MSG_WINDOW_NEW_SONG_ROW.to_string()]].concat());
    assert!(reader.click_subwindow_row(MSG_WINDOW_NEW_SONG_ROW));
    assert_eq!(reader.subwindow_title(), Some(MSG_NEW_SONG_PROMPT), "the name is asked");
    assert!(reader.type_in_box(NEW_SONG));
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_ACTIVE_SONG_LABEL), Some(NEW_SONG), "the new song is current");
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB), "the page stays on its Song tab");
    open_song_choice(&mut reader);
    let first = songs.first().expect("the tests' set has a song");
    assert!(reader.click_subwindow_row(first));
    assert_eq!(reader.value(MSG_ACTIVE_SONG_LABEL), Some(first.as_str()));
}

/// Where the tests save the set files they write, a file a test.
pub(super) fn saved_path(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WINDOW_TESTS_FOLDER);
    std::fs::create_dir_all(&folder).expect("the tests' folder is made");
    folder.canonicalize().expect("the folder has a whole path").join(name)
}

/// The reader on a new set, which has no file.
fn on_new_set() -> UiDescriptionReader {
    UiDescriptionReader::of(UiWindow::on_set(None).expect("a new set opens"))
}

/// Rename the current song, which leaves the set with an unsaved change.
fn rename_song(window: &mut UiWindow) {
    let song = window.session.document.current_song_name().to_string();
    let renamed = (window.session.document)
        .change_whole_set(|scope, _| ListedItem::song(&song).rename(scope, NEW_SONG));
    renamed.expect("the song is renamed");
    window.session.document.record_edit();
}

/// The file that a name typed without its suffix is saved in, with none there yet.
fn file_of_typed(typed: &Path) -> PathBuf {
    let file = typed.with_extension(SET_EXTENSIONS[0]);
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&file);
    file
}

/// Save asks where a new set goes, offering a name with the set's suffix, and the file chosen, its suffix added,
/// contains the set, read back the same. Save then offers the set's own name, where ENTER writes an edit, or says that
/// nothing has changed.
#[test]
fn save_asks_where_a_new_set_goes_writes_there_and_reads_back_the_same() {
    let mut reader = on_new_set();
    reader.send(choose(Command::Save));
    assert_eq!(reader.subwindow_title(), Some(MSG_SAVE_SET_TITLE));
    assert!(reader.box_text().is_some_and(|name| SET_FILES.is_name_of(name)), "a name is offered");
    let typed = saved_path(NEW_SET_FILE);
    let file = file_of_typed(&typed);
    reader.choose_path(&typed);
    assert!(file.exists(), "the file chosen is written, its suffix added");
    assert!(!reader.is_subwindow_open(), "the dialog closes");
    let document = &reader.window().session.document;
    assert!(!document.is_dirty());
    let read = Document::open(&file).expect("the saved set opens");
    assert_eq!(read.file_text(), document.file_text(), "the file reads back the same");
    save_own_name(&mut reader);
    let said = reader.window().session.status().text.clone();
    assert!(said.contains(&file.display().to_string()), "nothing has changed: {said}");
    reader.change_window(rename_song);
    save_own_name(&mut reader);
    let read = Document::open(&file).expect("the saved set opens");
    assert!(read.setlist().song(NEW_SONG).is_some(), "Save writes the edit");
}

/// Save, and ENTER on the set's own name offered there.
pub(super) fn save_own_name(reader: &mut UiDescriptionReader) {
    reader.send(choose(Command::Save));
    let own = reader.window().session.document.file_name();
    assert_eq!(reader.box_text().map(str::to_string), own, "the set's own name is offered");
    reader.press(Key::Enter);
}

/// A set an older version wrote opens converted and unsaved, and Save, with nothing edited, writes it in the layout of
/// today, so that it opens again with nothing to convert.
#[test]
fn save_writes_a_set_converted_from_an_older_version_with_nothing_edited() {
    let older = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/data/opening/older_version.yml");
    let file = saved_path("converted.yml");
    std::fs::copy(older, &file).expect("the older set is copied");
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::Open));
    reader.choose_path(&file);
    let path = file.display().to_string();
    let status = |reader: &UiDescriptionReader| reader.window().session.status().text.clone();
    assert!(status(&reader).contains(MSG_CONVERTED), "{}", status(&reader));
    save_own_name(&mut reader);
    assert_eq!(status(&reader), named(MSG_SAVED, &[(fill::PATH, path.as_str().into())]));
    let again = Document::open_with_note(&file).expect("the saved set opens");
    assert_eq!(again.note, None, "the file has nothing left to convert");
    save_own_name(&mut reader);
    assert_eq!(status(&reader), named(MSG_FILE_UNCHANGED, &[(fill::PATH, path.as_str().into())]));
}

/// The top bar's Save button as it is shown; none where the bar has no Save.
fn top_bar_save(reader: &UiDescriptionReader) -> Option<Availability> {
    let save =
        reader.top_bar()?.set_buttons.iter().find(|button| button.action == Command::Save)?;
    Some(save.availability)
}

/// The top bar's Save is dim while the set has nothing unsaved and in its own ink once an edit leaves something
/// unsaved, and a click on it while dim still opens its dialog.
#[test]
fn save_is_dim_with_nothing_unsaved_lit_after_an_edit_and_a_click_on_it_while_dim_still_saves() {
    let mut reader = on_new_set();
    let idle = Some(Availability::Idle);
    assert_eq!(top_bar_save(&reader), idle, "a new set has nothing unsaved");
    reader.send(choose(Command::Save));
    let typed = saved_path(DIM_SAVE_FILE);
    let file = file_of_typed(&typed);
    reader.choose_path(&typed);
    assert!(file.exists(), "Save dim still saves");
    assert_eq!(top_bar_save(&reader), idle, "a saved set has nothing unsaved");
    reader.change_window(rename_song);
    assert_eq!(top_bar_save(&reader), Some(Availability::Enabled), "an edit lights Save");
    save_own_name(&mut reader);
    assert_eq!(top_bar_save(&reader), idle, "Save leaves nothing unsaved");
}

/// Save on a protected set refuses its own name in the status and stays open, and another name saves a copy, which is
/// the set's file from then on.
#[test]
fn a_protected_sets_save_refuses_its_own_name_and_saves_a_copy_by_another() {
    let mut reader = UiDescriptionReader::new();
    save_own_name(&mut reader);
    let own = reader.window().session.document.file_name().unwrap_or_default();
    let refused = named(ERR_SET_PROTECTED, &[(fill::NAME, own.as_str().into())]);
    assert_eq!(reader.window().session.status().text, refused);
    let copy = saved_path("protected_copy.yml");
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&copy);
    reader.choose_path(&copy);
    let session = &reader.window().session;
    let read = Document::open(&copy).expect("the copy opens");
    assert_eq!(read.setlist().song_names(), session.document.setlist().song_names());
    assert_eq!(session.document.path(), Some(copy.as_path()), "the copy is the set's file now");
    assert_eq!(reader.window().page_address(), &PageAddress::Arrange);
}

/// Quit, and the window's close button, quit at once where the set has no unsaved changes; where it has, they ask
/// first: Cancel leaves the window open, "Quit without saving" quits, and "Save, then Quit" saves, asking where a new
/// set goes, and quits once it is saved.
#[test]
fn quit_asks_first_where_the_set_has_unsaved_changes_and_saves_then_quits_when_asked() {
    let mut reader = on_new_set();
    let quits = [UiEngineRequest::Quit];
    assert_eq!(reader.send(UiUserInput::Closing), quits, "a set with no changes quits");
    reader.change_window(rename_song);
    for input in [choose(Command::Quit), UiUserInput::Closing] {
        assert_eq!(reader.send(input), [], "unsaved changes ask first");
        assert_eq!(reader.subwindow_title(), Some(MSG_QUIT_TITLE));
        reader.press(Key::Escape);
        assert!(!reader.is_subwindow_open(), "Cancel leaves the window open");
    }
    reader.send(choose(Command::Quit));
    assert_eq!(reader.send(choose(Command::Discard)), quits, "quit without saving");
    reader.send(choose(Command::Quit));
    assert_eq!(reader.press(Key::Enter), [], "ENTER saves first");
    assert_eq!(reader.subwindow_title(), Some(MSG_SAVE_SET_TITLE), "where is asked");
    let typed = saved_path(NEW_SONG);
    std::fs::write(file_of_typed(&typed), "").expect("the file writes");
    assert_eq!(reader.choose_path(&typed), [], "a set there already is asked about first");
    assert_eq!(reader.press(Key::Enter), quits, "saved, then quit");
}

/// "Save, then Quit" is given up where the dialog that asks where the set goes is cancelled: the window stays, and a
/// Save afterwards saves without quitting.
#[test]
fn save_then_quit_is_given_up_where_its_dialog_is_cancelled() {
    let mut reader = on_new_set();
    reader.change_window(rename_song);
    reader.send(choose(Command::Quit));
    reader.press(Key::Enter);
    assert_eq!(reader.press(Key::Escape), [], "the window stays");
    assert!(!reader.is_subwindow_open(), "the dialog closes");
    assert!(reader.window().session.document.is_dirty(), "nothing is saved");
    reader.send(choose(Command::Save));
    let file = file_of_typed(&saved_path(GIVEN_UP_QUIT_FILE));
    assert_eq!(reader.choose_path(&file), [], "saved, the window staying");
    assert!(!reader.window().session.document.is_dirty(), "the set is saved");
}

/// New starts a new set at once where the set open has no unsaved changes; where it has, it asks first: Cancel leaves
/// the set open, and "New set without saving" starts the new one, the status saying so.
#[test]
fn new_starts_a_new_set_asking_first_over_unsaved_changes() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::NewSet));
    assert_eq!(reader.window().session.document.path(), None, "at once with no changes");
    assert_eq!(reader.window().session.status().text, MSG_STARTED_NEW);
    reader.change_window(rename_song);
    reader.send(choose(Command::NewSet));
    reader.press(Key::Escape);
    let has_song = |reader: &UiDescriptionReader| {
        reader.window().session.document.setlist().song(NEW_SONG).is_some()
    };
    assert!(has_song(&reader), "Cancel leaves the set open");
    reader.send(choose(Command::NewSet));
    reader.send(choose(Command::Discard));
    assert!(!has_song(&reader), "a new set is started");
    assert!(!reader.window().session.document.is_dirty());
}
