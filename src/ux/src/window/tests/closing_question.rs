// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The question asked before a page a person has filled in closes, seen on the song wizard's: every way that would close
//! it asks first, before anything changes; NO leaves everything as it was, and YES does all that was asked for.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_strings::importing::MSG_IMPORT_TITLE;
use llamatron_strings::labels::PageName;
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;
use llamatron_strings::{labels, messages};

use crate::testing::constants::{ADD_KEY, CLOSING_FOLDER, NEW_SONG, TEST_SET, UNDO_KEY};
use crate::testing::live_pages::live_addresses;
use crate::testing::{click_inputs, UiDescriptionReader};
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::{UiChosenPath, UiClickCount, UiDroppedFile, UiUserInput};
use crate::window::targets::UiTargetId;
use crate::window::tests::choose;
use crate::window::tests::import_midi::open_import;
use crate::window::tests::path::test_names::{PATTERN, PATTERN_PART};
use crate::window::tests::song_wizard::{raise_tempo, set_of_songs, SONG_WIZARD_KEY};
use crate::window::UiWindow;

/// The key that opens File settings wherever the cursor is.
const SET_SETTINGS_KEY: Key = Key::Control('f');
/// How many dialogs, one after another, the walk of every command answers.
const MOST_DIALOGS: usize = 3;
/// How many songs a set to choose another song in has.
const SONGS: i64 = 2;

/// A way a person leaves the wizard; what the display engine is asked for.
type UiWayOut = fn(&mut UiDescriptionReader) -> Vec<UiEngineRequest>;

/// What the window stands on: the pages open, the set, the current song, the set's file, and the wizard with its
/// choices.
#[derive(Debug, PartialEq)]
struct UiStanding {
    path: Vec<String>,
    set: Setlist,
    song: String,
    file: Option<String>,
    wizard: Option<SharedPending>,
}

impl UiStanding {
    fn of(reader: &UiDescriptionReader) -> UiStanding {
        let document = &reader.window().session.document;
        UiStanding {
            path: reader.path(),
            set: document.setlist().clone(),
            song: document.current_song_name().to_string(),
            file: document.file_name(),
            wizard: filled_in(reader.window()),
        }
    }
}

/// The object a person has filled in on a page open; none where no page's closing would ask.
fn filled_in(window: &UiWindow) -> Option<SharedPending> {
    let mut objects = window.session.navigation.trail().pages().filter_map(|visit| {
        visit.address.pending().filter(|object| object.closing_question().is_some())
    });
    objects.next().cloned()
}

fn is_asked(reader: &UiDescriptionReader) -> bool {
    reader.subwindow_title() == Some(messages::MSG_WIZARD_CLOSE_QUESTION)
}

/// A set of two songs, the first shown.
fn two_songs() -> UiDescriptionReader {
    let document = Document::new(set_of_songs(SONGS), None);
    UiDescriptionReader::of(UiWindow::new(SetSession::new(document)))
}

/// The wizard opened over File settings on a set of two songs, nothing chosen yet.
fn untouched_wizard() -> UiDescriptionReader {
    let mut reader = two_songs();
    reader.press(SET_SETTINGS_KEY);
    reader.press(SONG_WIZARD_KEY);
    reader
}

/// The same with a tempo chosen.
fn chosen_wizard() -> UiDescriptionReader {
    let mut reader = untouched_wizard();
    raise_tempo(&mut reader);
    reader
}

/// Hold that a way out asks before anything changes, and that NO leaves everything as it was, then go that way again and
/// answer YES; what the display engine is asked for.
fn leave(reader: &mut UiDescriptionReader, way: UiWayOut) -> Vec<UiEngineRequest> {
    let before = UiStanding::of(reader);
    assert_eq!(way(reader), Vec::new());
    assert!(is_asked(reader), "the question is asked first");
    assert_eq!(UiStanding::of(reader), before, "nothing changes while the question stands");
    reader.press(Key::Escape);
    assert!(!is_asked(reader));
    assert_eq!(UiStanding::of(reader), before, "NO leaves everything as it was");
    way(reader);
    assert!(is_asked(reader), "the question is asked again");
    reader.press(Key::Enter)
}

fn open_set_page(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.press(SET_SETTINGS_KEY)
}

/// A click on the current song's name in the top bar.
fn open_song_page(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(choose(Command::SongSettings))
}

/// The set's other song chosen in the songs' dropdown.
fn choose_other_song(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(choose(Command::Songs));
    let current = reader.window().session.document.current_song_name().to_string();
    let songs = reader.subwindow_rows();
    let other = songs.iter().find(|name| name.starts_with(NEW_SONG) && **name != current);
    assert!(reader.click_subwindow_row(other.expect("the set has another song")));
    Vec::new()
}

/// The songs' dropdown's last row, which adds a song.
fn add_song(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(choose(Command::Songs));
    assert!(reader.click_subwindow_row(MSG_WINDOW_ADD_ROW));
    Vec::new()
}

/// Ctrl+N in the songs' dropdown.
fn add_song_by_key(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(choose(Command::Songs));
    reader.press(ADD_KEY)
}

/// The Import MIDI dialog's first button.
fn answer_import(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORT_TITLE), "the import's dialog is open");
    reader.send(choose(Command::Yes))
}

/// Another set's file chosen in the system's chooser.
fn open_other_set(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(UiUserInput::Chosen(UiChosenPath { path: Some(TEST_SET.to_string()) }))
}

/// Another set's file dropped on the window.
fn drop_other_set(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(UiUserInput::Dropped(UiDroppedFile { path: TEST_SET.to_string() }))
}

fn start_new_set(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(choose(Command::NewSet))
}

fn quit(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(choose(Command::Quit))
}

/// The window's own close button.
fn close_window(reader: &mut UiDescriptionReader) -> Vec<UiEngineRequest> {
    reader.send(UiUserInput::Closing)
}

/// The file name of the set the ways out open.
fn other_set_file() -> Option<String> {
    Path::new(TEST_SET).file_name().map(|name| name.to_string_lossy().into_owned())
}

/// Every way out of a wizard nothing was chosen in goes ahead at once.
#[test]
fn no_way_out_of_an_untouched_wizard_asks() {
    let ways: Vec<UiWayOut> = vec![
        open_set_page,
        open_song_page,
        choose_other_song,
        add_song,
        open_other_set,
        drop_other_set,
        start_new_set,
        quit,
        close_window,
    ];
    for (at, way) in ways.into_iter().enumerate() {
        let mut reader = untouched_wizard();
        way(&mut reader);
        assert!(!is_asked(&reader), "way {at} asks");
    }
}

/// Ctrl+F with File settings open under the wizard asks, and YES shows File settings, every page over it closed.
#[test]
fn opening_file_settings_again_under_a_wizard_with_choices_asks_first() {
    let mut reader = chosen_wizard();
    let open = reader.path();
    leave(&mut reader, open_set_page);
    assert_eq!(reader.path(), open[..=1]);
}

/// The song's name in the top bar asks too, and YES shows File settings on its Song tab.
#[test]
fn the_songs_name_shows_the_song_tab_under_a_wizard_with_choices_once_answered_yes() {
    let mut reader = chosen_wizard();
    let open = reader.path();
    leave(&mut reader, open_song_page);
    assert_eq!(reader.path(), open[..=1]);
    assert_eq!(reader.chosen_tab(), Some(labels::MSG_SONG_TAB));
}

/// A pattern whose page is under the wizard asks as it is clicked in the sidebar, as ENTER opens it there, and as the
/// arrows reach it: YES shows it, the keys going to the page ENTER opens, else staying on the list.
#[test]
fn a_pattern_open_under_a_wizard_with_choices_asks_first_from_the_sidebar() {
    let click: UiWayOut = |reader| {
        assert!(reader.click(PATTERN, UiClickCount::Single));
        Vec::new()
    };
    let open: UiWayOut = |reader| {
        assert!(reader.click(PATTERN, UiClickCount::Single));
        reader.press(Key::Escape);
        reader.press(Key::Enter)
    };
    let browse: UiWayOut = |reader| {
        let rows = reader.sidebar_rows();
        let at = rows.iter().position(|row| row == PATTERN).expect("the pattern is listed");
        assert!(reader.click(&rows[at + 1], UiClickCount::Single));
        assert!(!is_asked(reader), "a pattern of no page open asks nothing");
        reader.press(Key::Up)
    };
    let pattern_page = pattern_on_top().path();
    let mut leaving = Vec::new();
    for (way, keys_in) in [(click, KeyRegion::List), (open, KeyRegion::Page)] {
        let mut reader = pattern_under_wizard();
        leave(&mut reader, way);
        leaving.push((reader, keys_in));
    }
    let mut browsed = pattern_under_wizard();
    browse(&mut browsed);
    assert!(is_asked(&browsed));
    browsed.press(Key::Enter);
    leaving.push((browsed, KeyRegion::List));
    for (reader, keys_in) in leaving {
        assert_eq!(reader.path(), pattern_page, "every page over the pattern's closed");
        assert_eq!(reader.caption().as_deref(), Some(PATTERN_PART));
        assert_eq!(reader.window().session.navigation.region(), keys_in);
    }
}

/// A pattern's page opened from the sidebar.
fn pattern_on_top() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::PATTERNS));
    assert!(reader.click(PATTERN, UiClickCount::Double));
    reader
}

/// The wizard with a choice made over that page.
fn pattern_under_wizard() -> UiDescriptionReader {
    let mut reader = pattern_on_top();
    reader.press(SONG_WIZARD_KEY);
    raise_tempo(&mut reader);
    reader
}

/// Another song chosen asks, the song shown staying current until YES.
#[test]
fn choosing_another_song_with_a_wizard_with_choices_open_asks_first() {
    let mut reader = chosen_wizard();
    let song = UiStanding::of(&reader).song;
    leave(&mut reader, choose_other_song);
    let after = UiStanding::of(&reader);
    assert_ne!(after.song, song, "the other song is current");
    assert_eq!(after.wizard, None);
}

/// "+ Add", and Ctrl+N in the dropdown, ask before the new song's name is asked; NO to the name adds nothing and leaves
/// the wizard open.
#[test]
fn adding_a_song_with_a_wizard_with_choices_open_asks_first() {
    let ways: Vec<UiWayOut> = vec![add_song, add_song_by_key];
    for way in ways {
        let mut reader = chosen_wizard();
        let before = UiStanding::of(&reader);
        leave(&mut reader, way);
        assert_eq!(reader.subwindow_title(), Some(messages::MSG_NEW_SONG_PROMPT));
        reader.press(Key::Escape);
        assert_eq!(UiStanding::of(&reader), before, "no name, no song");
        leave(&mut reader, way);
        reader.press(Key::Enter);
        let after = UiStanding::of(&reader);
        assert_eq!(after.set.song_names().len(), before.set.song_names().len() + 1);
        assert_eq!(after.wizard, None);
    }
}

/// Import MIDI's first button asks before the song is added, NO showing the import's dialog again as it was.
#[test]
fn importing_a_song_with_a_wizard_with_choices_open_asks_first() {
    let mut reader = chosen_wizard();
    open_import(&mut reader, CLOSING_FOLDER);
    let before = UiStanding::of(&reader);
    leave(&mut reader, answer_import);
    let after = UiStanding::of(&reader);
    assert_eq!(after.set.song_names().len(), before.set.song_names().len() + 1);
    assert_eq!(after.wizard, None);
}

/// Another set opened, chosen in the system's chooser or dropped on the window, asks first.
#[test]
fn opening_another_set_with_a_wizard_with_choices_open_asks_first() {
    let ways: Vec<UiWayOut> = vec![open_other_set, drop_other_set];
    for way in ways {
        let mut reader = chosen_wizard();
        leave(&mut reader, way);
        let after = UiStanding::of(&reader);
        assert_eq!((after.file, after.wizard), (other_set_file(), None));
    }
}

/// A set file that does not open leaves the wizard open, YES or not.
#[test]
fn a_set_that_does_not_open_leaves_the_wizard_with_its_choices() {
    let mut reader = chosen_wizard();
    let before = UiStanding::of(&reader);
    let missing = UiDroppedFile { path: format!("{NEW_SONG}.yml") };
    reader.send(UiUserInput::Dropped(missing));
    assert!(is_asked(&reader));
    reader.press(Key::Enter);
    assert!(reader.status().is_some_and(|status| status.is_refusal));
    assert_eq!(UiStanding::of(&reader), before);
}

#[test]
fn a_new_set_with_a_wizard_with_choices_open_asks_first() {
    let mut reader = chosen_wizard();
    let before = UiStanding::of(&reader);
    leave(&mut reader, start_new_set);
    let after = UiStanding::of(&reader);
    assert_ne!(after.set, before.set);
    assert_eq!(after.wizard, None);
}

/// Quit, and the window's close button, ask first, and YES quits.
#[test]
fn quitting_with_a_wizard_with_choices_open_asks_first() {
    let ways: Vec<UiWayOut> = vec![quit, close_window];
    for way in ways {
        assert_eq!(leave(&mut chosen_wizard(), way), [UiEngineRequest::Quit]);
    }
}

/// Where the set has unsaved changes too, the wizard's question comes first and the set's after it, and NO to either
/// changes nothing.
#[test]
fn unsaved_changes_are_asked_about_after_the_wizards_choices() {
    let ways: Vec<(UiWayOut, &str)> = vec![
        (open_other_set, messages::MSG_UNSAVED_TITLE),
        (start_new_set, messages::MSG_UNSAVED_TITLE),
        (quit, messages::MSG_QUIT_WITHOUT_SAVING_TITLE),
        (close_window, messages::MSG_QUIT_WITHOUT_SAVING_TITLE),
    ];
    for (way, title) in ways {
        let mut reader = UiDescriptionReader::new();
        reader.send(choose(Command::InsertScene));
        assert!(reader.window().session.document.is_dirty());
        reader.press(SONG_WIZARD_KEY);
        raise_tempo(&mut reader);
        let before = UiStanding::of(&reader);
        assert_eq!(leave(&mut reader, way), Vec::new());
        assert_eq!(reader.subwindow_title(), Some(title), "the set's question follows");
        reader.press(Key::Escape);
        assert_eq!(UiStanding::of(&reader), before, "{title} NO changes nothing");
        leave(&mut reader, way);
        // The answer both questions open on goes on without saving.
        let is_quitting = reader.press(Key::Enter) == [UiEngineRequest::Quit];
        assert_ne!(is_quitting, title == messages::MSG_UNSAVED_TITLE);
        assert_ne!(is_quitting, UiStanding::of(&reader).wizard.is_none(), "{title} YES");
    }
}

/// An undo that takes away the scene whose page is under the wizard closes that page and the pages opened over it, but
/// never the wizard.
#[test]
fn an_undo_that_takes_away_the_page_under_a_wizard_with_choices_leaves_the_wizard() {
    for page_over in [None, Some(PATTERN)] {
        let mut reader = UiDescriptionReader::new();
        let mut left = reader.path();
        reader.send(choose(Command::InsertScene));
        reader.press(Key::Enter);
        assert_ne!(reader.path(), left, "the new scene's page is open");
        reader.press(SONG_WIZARD_KEY);
        raise_tempo(&mut reader);
        let wizard = filled_in(reader.window());
        left.extend(reader.path().pop());
        if let Some(pattern) = page_over {
            assert!(reader.click_mode(PageName::PATTERNS));
            assert!(reader.click(pattern, UiClickCount::Double));
        }
        reader.press(UNDO_KEY);
        assert_eq!(reader.path(), left, "Arrange and the wizard stay open");
        assert_eq!(filled_in(reader.window()), wizard, "its choices are as they were");
    }
}

/// What the walks below go through: a wizard with choices over a page of each kind, on the tests' set.
struct UiWalk {
    wizard: SharedPending,
    set: Setlist,
    pages: Vec<PageAddress>,
}

impl UiWalk {
    fn new() -> UiWalk {
        let wizard = filled_in(chosen_wizard().window()).expect("the wizard has a choice");
        let set = UiDescriptionReader::new().window().session.document.setlist().clone();
        let kind = |address: &PageAddress| match address {
            PageAddress::Item { mode, .. } => format!("{mode:?}"),
            PageAddress::Track { half, .. } => format!("{half:?}"),
            other => format!("{:?}", std::mem::discriminant(other)),
        };
        let mut kinds = Vec::new();
        let mut pages = live_addresses(&Document::new(set.clone(), None));
        pages.retain(|address| {
            let is_new = !kinds.contains(&kind(address));
            kinds.push(kind(address));
            is_new
        });
        UiWalk { wizard, set, pages }
    }

    /// The pages shown in turn: the wizard itself, none, then each other page over it.
    fn shown(&self) -> impl Iterator<Item = Option<&PageAddress>> {
        std::iter::once(None).chain(self.pages.iter().map(Some))
    }

    /// A window on one of them, every other page open under the wizard.
    fn window(&self, shown: Option<&PageAddress>) -> UiWindow {
        let document = Document::new(self.set.clone(), None);
        let mut window = UiWindow::new(SetSession::new(document));
        let wizard = PageAddress::Pending(self.wizard.clone());
        for page in self.pages.iter().filter(|page| Some(*page) != shown) {
            window.session.navigation.open(page.clone());
        }
        window.session.navigation.open(wizard.clone());
        assert!(window.open(shown.unwrap_or(&wizard).clone()));
        window
    }
}

/// Hold that the wizard is open with choices and that the program is not asked to quit, after some inputs and after
/// ENTER on each dialog they open, up to the wizard's own question; whether that was asked.
fn asks_or_stays(window: UiWindow, inputs: Vec<UiUserInput>, what: &str) -> bool {
    let mut reader = UiDescriptionReader::of(window);
    let mut asked: Vec<UiEngineRequest> =
        inputs.into_iter().flat_map(|input| reader.send(input)).collect();
    for _ in 0..MOST_DIALOGS {
        if is_asked(&reader) || !reader.is_subwindow_open() {
            break;
        }
        asked.extend(reader.press(Key::Enter));
    }
    assert!(!asked.contains(&UiEngineRequest::Quit), "{what} quits");
    assert!(filled_in(reader.window()).is_some(), "{what} drops the choices");
    is_asked(&reader)
}

/// No command of the program's drops the choices without the question, whatever page is under the wizard or over it. The
/// wizard's own Apply, which does what the choices are for, is no such way.
#[test]
fn no_command_drops_a_wizards_choices_without_asking() {
    let walk = UiWalk::new();
    let mut asking = Vec::new();
    for command in Command::in_key_order().filter(|command| *command != Command::Apply) {
        for shown in walk.shown() {
            let what = format!("{command:?} on {shown:?}");
            if asks_or_stays(walk.window(shown), vec![choose(command)], &what) {
                asking.push(command);
            }
        }
    }
    let ways = [
        Command::Back,
        Command::BackToArrange,
        Command::SetSettings,
        Command::SongSettings,
        Command::Songs,
        Command::NewSet,
        Command::Quit,
    ];
    for command in ways {
        assert!(asking.contains(&command), "{command:?} asks: {asking:?}");
    }
}

/// No click drops the choices without the question: a double click, whose first click does what one alone does, on each
/// part of the path, each place of the page shown, and each row of each of the sidebar's lists.
#[test]
fn no_click_drops_a_wizards_choices_without_asking() {
    let walk = UiWalk::new();
    for shown in walk.shown() {
        let mut window = walk.window(shown);
        let places = window.describe_page().places();
        let mut targets: Vec<(Option<SidebarMode>, UiTargetId)> =
            window.path().parts.iter().map(|part| (None, part.target)).collect();
        targets.extend(places.into_iter().map(|(target, _)| (None, target)));
        for mode in window.modes() {
            window.choose_mode(mode);
            let rows = window.sidebar().list.places();
            targets.extend(rows.into_iter().map(|(target, _)| (Some(mode), target)));
        }
        let asking = targets.into_iter().filter(|(mode, target)| {
            let mut window = walk.window(shown);
            if let Some(mode) = mode {
                window.choose_mode(*mode);
            }
            let what = format!("{target:?} of {mode:?} on {shown:?}");
            asks_or_stays(window, click_inputs(*target, UiClickCount::Double), &what)
        });
        // Every part of the path under the wizard's asks.
        assert!(asking.count() >= walk.pages.len(), "{shown:?}");
    }
}
