// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's page: its Set and Song tabs, the current song chosen and added on its Song tab, its Description there, Arrange's gear and the top
//! bar's song opening it there, and Save and Save As under its Set tab, saving to a file and reading back the same.

use std::path::{Path, PathBuf};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::saving::{save_as_offer, typed_set_path};
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::song;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{
    MSG_ACTIVE_SONG_LABEL, MSG_DESCRIPTION_LABEL, MSG_GLOBAL_TAB, MSG_NAME_LABEL, MSG_SET_TAB,
    MSG_SONG_TAB,
};
use llamatron_strings::messages::{
    MSG_CONVERTED, MSG_FILE_UNCHANGED, MSG_NEW_SONG_PROMPT, MSG_PROTECTED_TITLE,
    MSG_QUIT_WITHOUT_SAVING_TITLE, MSG_SAVED, MSG_STARTED_NEW,
};
use llamatron_strings::text::window::MSG_WINDOW_NEW_SONG_ROW;
use llamatron_strings::{fill, named};

use crate::description::details::UiFieldControl;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::{
    DIM_SAVE_FILE, NEW_SET_FILE, NEW_SONG, SET_PAGE, UNDO_KEY, WINDOW_TESTS_FOLDER,
};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::engine_request::{FileChoice, UiEngineRequest};
use crate::window::input::{UiChosenPath, UiClickCount, UiUserInput};
use crate::window::tests::{choose, key, top_bar};
use crate::window::UiWindow;

/// The actions of the buttons under the page shown.
fn page_buttons(reader: &UiDescriptionReader) -> Vec<Command> {
    reader.buttons(KeyRegion::PageButtons).into_iter().map(|button| button.action).collect()
}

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

/// The set's page, named Global/File Settings in the crumbs, shows its Global tab first with no buttons under it, then
/// its Set tab, then its Song tab (3638 A), New, Open, Save and Save As standing under the Set tab alone, the song's
/// Delete under the Song tab.
#[test]
fn the_sets_page_shows_its_global_tab_then_its_set_tab_with_save_and_save_as_then_its_song_tab() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SetSettings));
    assert_eq!(reader.caption().as_deref(), Some(SET_PAGE), "the crumbs name the page");
    assert_eq!(reader.tab_titles(), [MSG_GLOBAL_TAB, MSG_SET_TAB, MSG_SONG_TAB]);
    assert_eq!(reader.chosen_tab(), Some(MSG_GLOBAL_TAB));
    assert!(page_buttons(&reader).is_empty(), "no buttons under the Global tab");
    assert!(reader.click(MSG_SET_TAB, UiClickCount::Single));
    let buttons = [Command::NewSet, Command::Open, Command::Save, Command::SaveAs];
    assert_eq!(page_buttons(&reader), buttons);
    assert!(reader.click(MSG_SONG_TAB, UiClickCount::Single));
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB));
    let song_buttons = [Command::Delete];
    assert_eq!(page_buttons(&reader), song_buttons, "the Song tab's own Delete alone, of the song");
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

/// A new song's name is refused where it is empty or another song's, the set's songs as they were.
#[test]
fn a_new_songs_name_is_refused_empty_or_in_use() {
    let first = songs_by_name(test_window().session.document.setlist())
        .first()
        .cloned()
        .unwrap_or_default();
    for name in ["", first.as_str()] {
        let mut reader = on_song_tab();
        open_song_choice(&mut reader);
        assert!(reader.click_subwindow_row(MSG_WINDOW_NEW_SONG_ROW));
        assert!(reader.type_in_box(name));
        reader.press(Key::Enter);
        assert!(reader.status().is_some_and(|status| status.is_refusal), "{name:?} is refused");
        assert_eq!(
            reader.value(MSG_ACTIVE_SONG_LABEL),
            Some(first.as_str()),
            "{name:?} adds no song"
        );
    }
}

/// Where the tests save the set files they write, a file a test.
pub(super) fn saved_path(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WINDOW_TESTS_FOLDER);
    std::fs::create_dir_all(&folder).expect("the tests' folder is made");
    folder.join(name)
}

/// Save on a set with no file asks the system's chooser where, offering a name with the set's suffix, and the file
/// chosen, its suffix added, holds the set,
/// read back the same; Save then writes an edit to it, and Save with nothing changed says so.
#[test]
fn save_asks_where_a_new_set_goes_writes_there_and_reads_back_the_same() {
    let mut window = UiWindow::on_set(None).expect("a new set opens");
    let asked = window.perform(choose(Command::Save));
    let offer = save_as_offer(None);
    let offered = typed_set_path(&offer.display().to_string());
    assert_eq!(offered.as_ref(), Some(&offer), "the name offered has the set's suffix already");
    assert_eq!(asked, [UiEngineRequest::ChooseFile(FileChoice::SaveAs { offer })]);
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
    window.perform(choose(Command::Save));
    assert!(
        window.session.status().text.contains(&file.display().to_string()),
        "{}",
        window.session.status().text
    );
    let song = window.session.document.current_song_name().to_string();
    let renamed = (window.session.document)
        .change_whole_set(|scope, _| ListedItem::song(&song).rename(scope, NEW_SONG));
    renamed.expect("the song is renamed");
    window.session.document.record_edit();
    window.perform(choose(Command::Save));
    let read = Document::open(&file).expect("the saved set opens");
    assert!(read.setlist().song(NEW_SONG).is_some(), "Save writes the edit");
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
    let path = file.display().to_string();
    reader.send(UiUserInput::Chosen(UiChosenPath { path: Some(path.clone()) }));
    let status = |reader: &UiDescriptionReader| reader.window().session.status().text.clone();
    assert!(status(&reader).contains(MSG_CONVERTED), "{}", status(&reader));
    reader.send(choose(Command::Save));
    assert_eq!(status(&reader), named(MSG_SAVED, &[(fill::PATH, path.as_str().into())]));
    let again = Document::open_with_note(&file).expect("the saved set opens");
    assert_eq!(again.note, None, "the file has nothing left to convert");
    reader.send(choose(Command::Save));
    assert_eq!(status(&reader), named(MSG_FILE_UNCHANGED, &[(fill::PATH, path.as_str().into())]));
}

/// The top bar's Save button as it stands; none where the bar has no Save.
fn top_bar_save(window: &mut UiWindow) -> Option<Availability> {
    let bar = top_bar(window);
    let save = bar.set_buttons.iter().find(|button| button.action == Command::Save);
    save.map(|button| button.availability)
}

/// The top bar's Save is dim while the set has nothing unsaved and in its own ink once an edit leaves something
/// unsaved, and a click on it while dim still saves: a new set's asks the system's chooser where it goes, and a saved
/// set's marks it saved, the status naming its file.
#[test]
fn save_is_dim_with_nothing_unsaved_lit_after_an_edit_and_a_click_on_it_while_dim_still_saves() {
    let mut window = UiWindow::on_set(None).expect("a new set opens");
    assert_eq!(
        top_bar_save(&mut window),
        Some(Availability::Idle),
        "a new set has nothing unsaved"
    );
    let asked = window.perform(choose(Command::Save));
    let offer = save_as_offer(None);
    assert_eq!(
        asked,
        [UiEngineRequest::ChooseFile(FileChoice::SaveAs { offer })],
        "Save dim still saves"
    );
    let path = saved_path(DIM_SAVE_FILE);
    let file = typed_set_path(&path.display().to_string()).expect("the file is named");
    let _ = std::fs::remove_file(&file);
    window.perform(UiUserInput::Chosen(UiChosenPath { path: Some(path.display().to_string()) }));
    assert!(file.exists(), "the file chosen is written");
    assert_eq!(
        top_bar_save(&mut window),
        Some(Availability::Idle),
        "a saved set has nothing unsaved"
    );
    let song = window.session.document.current_song_name().to_string();
    let renamed = (window.session.document)
        .change_whole_set(|scope, _| ListedItem::song(&song).rename(scope, NEW_SONG));
    renamed.expect("the song is renamed");
    window.session.document.record_edit();
    assert_eq!(top_bar_save(&mut window), Some(Availability::Enabled), "an edit lights Save");
    window.perform(choose(Command::Save));
    assert_eq!(top_bar_save(&mut window), Some(Availability::Idle), "Save leaves nothing unsaved");
    window.perform(choose(Command::Save));
    let status = window.session.status().text.clone();
    assert!(status.contains(&file.display().to_string()), "Save dim marks the set saved: {status}");
}

/// Save As asks the system's chooser, and saves a copy where it says; Save on a protected set asks first, YES going on
/// to Save As, and the set's own file is never written over.
#[test]
fn save_as_saves_a_copy_and_a_protected_sets_save_asks_to_save_a_copy() {
    let mut window = test_window();
    window.perform(choose(Command::Save));
    let asked_first = match &window.subwindow() {
        UiSubwindowDescription::Open { title, .. } => title == MSG_PROTECTED_TITLE,
        _ => false,
    };
    assert!(asked_first, "a protected set's Save asks first");
    let asked = window.perform(key(Key::Enter));
    assert_eq!(
        asked,
        [UiEngineRequest::ChooseFile(FileChoice::SaveAs {
            offer: save_as_offer(window.session.document.path())
        })],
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
    assert_eq!(window.page_address(), &PageAddress::Arrange);
}

/// Quit, and the window's close button, quit at once where the set has no unsaved changes; where it has, they ask
/// first: Cancel keeps the window, "Quit without saving" quits, and "Save, then Quit" saves, asking where a new set
/// goes, and quits once it is saved.
#[test]
fn quit_asks_first_where_the_set_has_unsaved_changes_and_saves_then_quits_when_asked() {
    let mut window = UiWindow::on_set(None).expect("a new set opens");
    assert_eq!(
        window.perform(UiUserInput::Closing),
        [UiEngineRequest::Quit],
        "a set with no changes quits"
    );
    window.session.document.record_edit();
    let song = window.session.document.current_song_name().to_string();
    let renamed = (window.session.document)
        .change_whole_set(|scope, _| ListedItem::song(&song).rename(scope, NEW_SONG));
    renamed.expect("the song is renamed");
    window.session.document.record_edit();
    for input in [choose(Command::Quit), UiUserInput::Closing] {
        assert_eq!(window.perform(input), Vec::new(), "unsaved changes ask first");
        let rows = match &window.subwindow() {
            UiSubwindowDescription::Open { title, .. } => Some(title.clone()),
            _ => None,
        };
        assert_eq!(rows.as_deref(), Some(MSG_QUIT_WITHOUT_SAVING_TITLE));
        window.perform(key(Key::Escape));
        assert!(!window.has_subwindow(), "Cancel keeps the window");
    }
    window.perform(choose(Command::Quit));
    assert_eq!(window.perform(key(Key::Enter)), [UiEngineRequest::Quit], "quit without saving");
    window.perform(choose(Command::Quit));
    window.perform(key(Key::Down));
    let asked = window.perform(key(Key::Enter));
    let offer = save_as_offer(None);
    assert_eq!(
        asked,
        [UiEngineRequest::ChooseFile(FileChoice::SaveAs { offer })],
        "Save asks where"
    );
    let path = saved_path(NEW_SONG);
    let file = typed_set_path(&path.display().to_string()).expect("the file is named");
    std::fs::write(&file, "").expect("the file writes");
    let chosen = UiUserInput::Chosen(UiChosenPath { path: Some(path.display().to_string()) });
    assert_eq!(window.perform(chosen), [], "a set there already is asked about first");
    assert_eq!(window.perform(key(Key::Enter)), [UiEngineRequest::Quit], "saved, then quit");
}

/// "Save, then Quit" is given up where the system's chooser closes with no file chosen: the window stays, and a Save
/// afterwards saves without quitting.
#[test]
fn save_then_quit_is_given_up_where_the_chooser_closes_with_no_file() {
    let mut window = UiWindow::on_set(None).expect("a new set opens");
    let song = window.session.document.current_song_name().to_string();
    let renamed = (window.session.document)
        .change_whole_set(|scope, _| ListedItem::song(&song).rename(scope, NEW_SONG));
    renamed.expect("the song is renamed");
    window.session.document.record_edit();
    window.perform(choose(Command::Quit));
    window.perform(key(Key::Down));
    window.perform(key(Key::Enter));
    let closed = UiUserInput::Chosen(UiChosenPath { path: None });
    assert_eq!(window.perform(closed), Vec::new(), "the window stays");
    assert!(window.session.document.is_dirty(), "nothing is saved");
    window.perform(choose(Command::Save));
    let path = saved_path("quit_given_up.yml");
    let chosen = UiUserInput::Chosen(UiChosenPath { path: Some(path.display().to_string()) });
    assert_eq!(window.perform(chosen), Vec::new(), "saved, the window staying");
    assert!(!window.session.document.is_dirty(), "the set is saved");
}

/// New starts a new set at once where the set open has no unsaved changes; where it has, it asks first, NO keeping the
/// set and YES starting the new one, the status saying so.
#[test]
fn new_starts_a_new_set_asking_first_over_unsaved_changes() {
    let mut window = test_window();
    window.perform(choose(Command::NewSet));
    assert_eq!(window.session.document.path(), None, "a set with no changes gives way at once");
    assert_eq!(window.session.status().text, MSG_STARTED_NEW);
    let song = window.session.document.current_song_name().to_string();
    let renamed = (window.session.document)
        .change_whole_set(|scope, _| ListedItem::song(&song).rename(scope, NEW_SONG));
    renamed.expect("the song is renamed");
    window.session.document.record_edit();
    window.perform(choose(Command::NewSet));
    window.perform(key(Key::Right));
    window.perform(key(Key::Enter));
    assert!(window.session.document.setlist().song(NEW_SONG).is_some(), "NO keeps the set");
    window.perform(choose(Command::NewSet));
    window.perform(key(Key::Enter));
    assert!(window.session.document.setlist().song(NEW_SONG).is_none(), "YES starts a new set");
    assert!(!window.session.document.is_dirty());
}
