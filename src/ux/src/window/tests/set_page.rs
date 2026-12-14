// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's page: its Set and Song tabs, the current song chosen and added on its Song tab, Arrange's gear and the top
//! bar's song opening it there, and Save and Save As under its Set tab, saving to a file and reading back the same.

use std::path::{Path, PathBuf};

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_session::document::Document;
use llamatron_session::saving::typed_set_path;
use llamatron_strings::labels::{MSG_NAME_LABEL, MSG_SET_TAB, MSG_SONG_TAB};
use llamatron_strings::messages::{MSG_NEW_SONG_PROMPT, MSG_PROTECTED_TITLE};
use llamatron_strings::text::window::MSG_WINDOW_NEW_SONG_ROW;

use crate::actions::UiActionId;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::keys::constants::{ENTER, ESCAPE};
use crate::looks::lists::songs_by_name;
use crate::testing::constants::{NAME_LETTER, NEW_SET_FILE, NEW_SONG, WINDOW_TESTS_FOLDER};
use crate::testing::{field_place, test_window, UiDescriptionReader};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::input::{UiChosenPath, UiClickCount, UiUserInput};
use crate::window::page_address::UiPageAddress;
use crate::window::tests::{choose, key};
use crate::window::UiWindow;

/// The titles of the tabs of the page shown.
fn tab_titles(reader: &UiDescriptionReader) -> Vec<String> {
    reader.details().iter().flat_map(|page| &page.tabs).map(|tab| tab.title.clone()).collect()
}

/// The actions of the buttons under the page shown.
fn page_buttons(reader: &UiDescriptionReader) -> Vec<UiActionId> {
    reader.details().iter().flat_map(|page| &page.buttons).map(|button| button.action).collect()
}

/// The title of the dialog open, where one is.
fn dialog_title(reader: &UiDescriptionReader) -> Option<String> {
    match reader.subwindow()? {
        UiSubwindowDescription::Open { title, .. } => Some(title.clone()),
        _ => None,
    }
}

/// The reader on the set's page's Song tab, as Arrange's gear opens it.
fn on_song_tab() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(
        reader.click_place(&UiCursorPlace::Corner, UiClickCount::Single),
        "Arrange shows its gear"
    );
    reader
}

/// Open the Song tab's choice of the current song, by a click on it.
fn open_song_choice(reader: &mut UiDescriptionReader) {
    let field = field_place(None, MSG_SONG_TAB);
    assert!(
        reader.click_place(&field, UiClickCount::Single),
        "the Song tab shows its choice of songs"
    );
}

/// The set's page shows its Set tab, then its Song tab, Save and Save As standing under the Set tab alone.
#[test]
fn the_sets_page_shows_its_set_tab_with_save_and_save_as_then_its_song_tab() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(UiActionId::SetSettings));
    assert_eq!(tab_titles(&reader), [MSG_SET_TAB, MSG_SONG_TAB]);
    assert_eq!(reader.chosen_tab(), Some(MSG_SET_TAB));
    assert_eq!(page_buttons(&reader), [UiActionId::Save, UiActionId::SaveAs]);
    assert!(reader.click(MSG_SONG_TAB, UiClickCount::Single));
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB));
    assert!(page_buttons(&reader).is_empty(), "Save and Save As stand under the Set tab alone");
}

/// Arrange's gear and the top bar's song each open the set's page on its Song tab: the choice of the current song,
/// then its name, then its settings, every one the song's own page showed.
#[test]
fn the_gear_and_the_top_bars_song_open_the_sets_page_on_its_song_tab() {
    let mut reader = on_song_tab();
    let current = test_window().session.document.current_song_name().to_string();
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB));
    assert_eq!(reader.value(MSG_SONG_TAB), Some(current.as_str()));
    assert_eq!(reader.value(MSG_NAME_LABEL), Some(current.as_str()));
    reader.press(ESCAPE);
    assert!(matches!(reader.page(), Some(UiPageDescription::Arrange(_))));
    reader.send(choose(UiActionId::SongSettings));
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB));
}

/// The Song tab's choice lists the set's songs by name, then "+ New Song", which asks the new song's name in a box on
/// the glass, OK adding it and making it current, the page staying on its Song tab; a song chosen there is made
/// current the same way.
#[test]
fn the_song_tabs_choice_makes_a_song_current_and_its_last_row_adds_one_by_the_name_asked() {
    let mut reader = on_song_tab();
    let songs = songs_by_name(&test_window().session.document);
    open_song_choice(&mut reader);
    let listed = reader.subwindow_rows();
    assert_eq!(listed, [songs.clone(), vec![MSG_WINDOW_NEW_SONG_ROW.to_string()]].concat());
    assert!(reader.click_subwindow_row(MSG_WINDOW_NEW_SONG_ROW));
    assert_eq!(dialog_title(&reader).as_deref(), Some(MSG_NEW_SONG_PROMPT), "the name is asked");
    assert!(reader.type_in_box(NEW_SONG));
    reader.press(ENTER);
    assert_eq!(reader.value(MSG_SONG_TAB), Some(NEW_SONG), "the new song is current");
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB), "the page stays on its Song tab");
    open_song_choice(&mut reader);
    let first = songs.first().expect("the tests' set has a song");
    assert!(reader.click_subwindow_row(first));
    assert_eq!(reader.value(MSG_SONG_TAB), Some(first.as_str()));
}

/// A new song's name is refused where it is empty, longer than a name may be, or another song's, the set's songs as
/// they were.
#[test]
fn a_new_songs_name_is_refused_empty_too_long_or_in_use() {
    let first = songs_by_name(&test_window().session.document).first().cloned().unwrap_or_default();
    let too_long = NAME_LETTER.repeat(usize::try_from(MAX_NAME_LENGTH).unwrap_or_default() + 1);
    for name in ["", too_long.as_str(), first.as_str()] {
        let mut reader = on_song_tab();
        open_song_choice(&mut reader);
        assert!(reader.click_subwindow_row(MSG_WINDOW_NEW_SONG_ROW));
        assert!(reader.type_in_box(name));
        reader.press(ENTER);
        assert!(reader.status().is_some_and(|status| status.is_refusal), "{name:?} is refused");
        assert_eq!(reader.value(MSG_SONG_TAB), Some(first.as_str()), "{name:?} adds no song");
    }
}

/// Where the tests save the set files they write, a file a test.
fn saved_path(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WINDOW_TESTS_FOLDER);
    std::fs::create_dir_all(&folder).expect("the tests' folder is made");
    folder.join(name)
}

/// Save on a set with no file asks the system's chooser where, and the file chosen, its suffix added, holds the set,
/// read back the same; Save then writes an edit to it, and Save with nothing changed says so.
#[test]
fn save_asks_where_a_new_set_goes_writes_there_and_reads_back_the_same() {
    let mut window = UiWindow::on_set(None).expect("a new set opens");
    let asked = window.perform(choose(UiActionId::Save));
    assert_eq!(asked, [UiEngineRequest::ChooseFile(UiFileChoice::SaveAs)]);
    let path = saved_path(NEW_SET_FILE);
    let file = typed_set_path(&path.display().to_string()).expect("the file is named");
    let _ = std::fs::remove_file(&file);
    window.perform(UiUserInput::Chosen(UiChosenPath { path: Some(path.display().to_string()) }));
    assert!(file.exists(), "the file chosen is written, its suffix added");
    assert!(!window.session.document.is_dirty());
    let read = Document::open(&file).expect("the saved set opens");
    assert_eq!(
        read.file_text(),
        window.session.document.file_text(),
        "the file reads back the same"
    );
    window.perform(choose(UiActionId::Save));
    assert!(window.notice.text.contains(&file.display().to_string()), "{}", window.notice.text);
    let song = window.session.document.current_song_name().to_string();
    let renamed = window.session.document.rename_named(SetSectionWords::SONGS, &song, NEW_SONG);
    renamed.expect("the song is renamed");
    window.session.document.record_edit();
    window.perform(choose(UiActionId::Save));
    let read = Document::open(&file).expect("the saved set opens");
    assert!(read.setlist().song(NEW_SONG).is_some(), "Save writes the edit");
}

/// Save As asks the system's chooser, and saves a copy where it says; Save on a protected set asks first, YES going on
/// to Save As, and the set's own file is never written over.
#[test]
fn save_as_saves_a_copy_and_a_protected_sets_save_asks_to_save_a_copy() {
    let mut window = test_window();
    window.perform(choose(UiActionId::Save));
    let asked_first = match &window.subwindow {
        UiSubwindowDescription::Open { title, .. } => title == MSG_PROTECTED_TITLE,
        _ => false,
    };
    assert!(asked_first, "a protected set's Save asks first");
    let asked = window.perform(key("Enter"));
    assert_eq!(
        asked,
        [UiEngineRequest::ChooseFile(UiFileChoice::SaveAs)],
        "YES goes on to Save As"
    );
    let copy = saved_path("protected_copy.yml");
    window.perform(UiUserInput::Chosen(UiChosenPath { path: Some(copy.display().to_string()) }));
    let read = Document::open(&copy).expect("the copy opens");
    assert_eq!(read.setlist().song_names(), window.session.document.setlist().song_names());
    assert_eq!(
        window.session.document.path(),
        Some(copy.as_path()),
        "the copy is the set's file now"
    );
    assert_eq!(window.page_address(), &UiPageAddress::Arrange);
}
