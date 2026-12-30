// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and Redo in the Import MIDI dialog, where a person fills in an object before it changes the set: they step back
//! and forward through the choices made there, the field changed shown under the cursor, and never reach the set behind
//! them; and on every page they step the set and say nothing in the status, while no dialog lets them through.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::importing::{
    MSG_IMPORT_AS_TRACKS, MSG_IMPORT_CHORDS, MSG_IMPORT_LONGEST, MSG_IMPORT_SONG_NAME,
};
use llamatron_strings::labels;
use llamatron_strings::text::window::MSG_WINDOW_NEW_SONG_ROW;

use crate::testing::constants::{
    EVERY_DIALOG_FOLDER, JUMP_KEY, MANIPULATE_KEY, NEW_SONG, REDO_KEY, TEST_SCENE, TEST_TRACK,
    UNDO_FOLDER, UNDO_KEY,
};
use crate::testing::live_pages::address_of_each_kind;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::adding_groups::setlist;
use crate::window::tests::choose;
use crate::window::tests::import_midi::{dropped, move_to_field, open_import, STEP_UP};

/// A MIDI file that is nowhere, whose import is refused in a notice.
const NO_SUCH_MIDI: &str = "no_such_file.mid";
/// The other key of Redo.
const REDO_KEY_ON_MAC: Key = Key::ShiftCommand('z');
/// The key that names what a page shows.
const NAME_KEY: Key = Key::Character('n');
/// A tempo typed a digit at a time.
const TYPED_TEMPO: i64 = 93;
/// A digit typed and then undone.
const UNDONE_DIGIT: Key = Key::Character('9');

/// The set behind what a person fills in, as every undo there must leave it: its content, whether it is unsaved, and the
/// steps of its own.
#[derive(Debug, PartialEq)]
struct UiSetBehind {
    set: Setlist,
    song: String,
    is_unsaved: bool,
    steps: u64,
    revision: u64,
}

impl UiSetBehind {
    fn of(reader: &UiDescriptionReader) -> UiSetBehind {
        let document = &reader.window().session.document;
        UiSetBehind {
            set: document.setlist().clone(),
            song: document.current_song_name().to_string(),
            is_unsaved: document.is_dirty(),
            steps: document.undo_step_count(),
            revision: document.revision(),
        }
    }
}

/// The tests' set with a step of its own to undo and another to redo.
fn changed_set() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::InsertScene));
    reader.send(choose(Command::InsertScene));
    reader.press(UNDO_KEY);
    assert!(reader.window().session.document.is_dirty(), "the set has a change");
    reader
}

fn status(reader: &UiDescriptionReader) -> String {
    reader.status().map(|status| status.text.clone()).unwrap_or_default()
}

fn value(reader: &UiDescriptionReader, label: &str) -> String {
    reader.value(label).unwrap_or_else(|| panic!("the page shows {label}")).to_string()
}

/// Tempo reached by the arrows and made one faster.
fn raise_tempo(reader: &mut UiDescriptionReader) {
    assert!(reader.move_to(labels::MSG_TEMPO_LABEL));
    reader.press(STEP_UP);
}

/// A row of the list that the Song tab's choice of song opens chosen: a song of the set, or the row that adds one.
fn choose_song(reader: &mut UiDescriptionReader, row: &str) {
    assert!(reader.click(labels::MSG_ACTIVE_SONG_LABEL, UiClickCount::Single));
    assert!(reader.click_subwindow_row(row), "the choice lists {row}");
}

/// A song of the set opened from the Song tab's choice.
fn turn_to(reader: &mut UiDescriptionReader, song: &str) {
    choose_song(reader, song);
    assert_eq!(value(reader, labels::MSG_ACTIVE_SONG_LABEL), song);
}

/// An undo takes back one edit and shows the song it was made in: a tempo raised in a song opened after an edit of
/// another is undone there, the song still open; and an edit undone comes back by a redo after another song was opened
/// and its tempo answered as it was.
#[test]
fn undo_takes_back_an_edit_in_the_song_it_was_made_in() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongSettings));
    let first = value(&reader, labels::MSG_ACTIVE_SONG_LABEL);
    choose_song(&mut reader, MSG_WINDOW_NEW_SONG_ROW);
    assert!(reader.type_in_box(NEW_SONG));
    reader.press(Key::Enter);
    raise_tempo(&mut reader);
    turn_to(&mut reader, &first);
    let tempo = value(&reader, labels::MSG_TEMPO_LABEL);
    raise_tempo(&mut reader);
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader, labels::MSG_ACTIVE_SONG_LABEL), first, "the song edited stays open");
    assert_eq!(value(&reader, labels::MSG_TEMPO_LABEL), tempo, "its tempo is taken back");

    turn_to(&mut reader, NEW_SONG);
    let shown = value(&reader, labels::MSG_TEMPO_LABEL);
    let number = shown.split_whitespace().next().expect("the tempo is a number").to_string();
    assert!(reader.move_to(labels::MSG_TEMPO_LABEL));
    reader.press(Key::Enter);
    assert!(reader.type_in_box(&number));
    reader.press(Key::Enter);
    reader.press(REDO_KEY);
    turn_to(&mut reader, &first);
    assert_ne!(value(&reader, labels::MSG_TEMPO_LABEL), tempo, "the redo is still there");
}

/// Digits typed after an undo start a number of their own, one step of its own, and never join the one undone.
#[test]
fn digits_typed_after_an_undo_start_a_number_of_their_own() {
    let mut reader = changed_set();
    reader.send(choose(Command::SongSettings));
    let tempo = labels::MSG_TEMPO_LABEL;
    raise_tempo(&mut reader);
    let raised = value(&reader, tempo);
    reader.press(UNDONE_DIGIT);
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader, tempo), raised);
    let typed = TYPED_TEMPO.to_string();
    for digit in typed.chars() {
        reader.press(Key::Character(digit));
    }
    assert!(value(&reader, tempo).starts_with(&typed), "{}", value(&reader, tempo));
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader, tempo), raised, "one undo takes the new number back");
}

/// What the Import MIDI dialog shows of a choice.
fn dialog_value(reader: &UiDescriptionReader, label: &str) -> String {
    reader.dialog_field(label).expect("the dialog shows the field").value_text.clone()
}

/// Ctrl+Z in the Import MIDI dialog puts its last choice back, the cursor on it, and with none left, or with a box open,
/// does nothing; the set under it never changes.
#[test]
fn undo_in_the_import_dialog_puts_its_choices_back_and_never_reaches_the_set() {
    let mut reader = changed_set();
    open_import(&mut reader, UNDO_FOLDER);
    let behind = UiSetBehind::of(&reader);
    let labels = [MSG_IMPORT_LONGEST, MSG_IMPORT_CHORDS];
    let values = |reader: &UiDescriptionReader| labels.map(|label| dialog_value(reader, label));
    let first = values(&reader);
    reader.press(UNDO_KEY);
    move_to_field(&mut reader, MSG_IMPORT_LONGEST);
    reader.press(STEP_UP);
    let longer = values(&reader);
    move_to_field(&mut reader, MSG_IMPORT_CHORDS);
    reader.press(Key::Space);
    let both = values(&reader);
    assert_eq!(both[1], MSG_IMPORT_AS_TRACKS);
    let steps = [
        (UNDO_KEY, MSG_IMPORT_CHORDS, &longer),
        (UNDO_KEY, MSG_IMPORT_LONGEST, &first),
        (UNDO_KEY, MSG_IMPORT_LONGEST, &first),
        (REDO_KEY, MSG_IMPORT_LONGEST, &longer),
        (REDO_KEY_ON_MAC, MSG_IMPORT_CHORDS, &both),
        (REDO_KEY, MSG_IMPORT_CHORDS, &both),
    ];
    for (key, label, shown) in steps {
        reader.press(key);
        assert_eq!(&values(&reader), shown, "{key:?} on {label}");
        assert!(reader.is_dialog_cursor_on(label), "the cursor shows {label}");
        assert_eq!(UiSetBehind::of(&reader), behind, "{key:?} never reaches the set");
    }
    assert!(reader.click_dialog_field(MSG_IMPORT_SONG_NAME, UiClickCount::Double));
    assert!(reader.type_in_box(NEW_SONG), "the name's box is open");
    reader.press(UNDO_KEY);
    assert_eq!(values(&reader), both, "with a box open nothing is undone");
    assert_eq!(UiSetBehind::of(&reader), behind);
}

/// A dialog opened over a page of the changed set, named by what it is.
type UiDialogOpening = (&'static str, fn(&mut UiDescriptionReader));

/// A pattern of the tests' set opened from its clip, the cursor in its drawing.
fn open_pattern(reader: &mut UiDescriptionReader) {
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Single));
    reader.press(JUMP_KEY);
}

/// Every window of settings: a step's Chord and Keyswitches, and an instrument's Keyswitch Map.
const SETTINGS_WINDOWS: [UiDialogOpening; 3] = [
    ("the Chord window", |reader| {
        open_pattern(reader);
        reader.press(Key::Character('h'));
    }),
    ("the Keyswitch window", |reader| {
        open_pattern(reader);
        reader.press(Key::Character('k'));
    }),
    ("a Keyswitch Map", |reader| {
        assert!(reader.open_instrument(TEST_TRACK));
        reader.send(choose(Command::KeyswitchMap));
    }),
];

/// Every other kind of dialog: a question, a text's box, a field's dropdown, a picker, Help, a notice, and an import
/// with a choice made.
const DIALOGS: [UiDialogOpening; 7] = [
    ("a question", |reader| {
        assert!(reader.click(TEST_SCENE, UiClickCount::Single));
        reader.press(Key::Backspace);
    }),
    ("a box", |reader| {
        assert!(reader.click(TEST_SCENE, UiClickCount::Double));
        reader.press(NAME_KEY);
    }),
    ("a dropdown", |reader| {
        assert!(reader.click(TEST_SCENE, UiClickCount::Double));
        assert!(reader.click(labels::MSG_GROOVE_LABEL, UiClickCount::Single));
    }),
    ("a picker", |reader| {
        open_pattern(reader);
        reader.press(MANIPULATE_KEY);
    }),
    ("Help", |reader| {
        reader.press(Key::F1);
    }),
    ("a notice", |reader| {
        reader.send(dropped(Path::new(NO_SUCH_MIDI)));
    }),
    ("an import", |reader| {
        open_import(reader, EVERY_DIALOG_FOLDER);
        move_to_field(reader, MSG_IMPORT_CHORDS);
        reader.press(Key::Space);
    }),
];

/// Ctrl+Z and Ctrl+Y after changes of the set made elsewhere: over every kind of dialog the set stays as it is, but for a
/// window of settings, over which it steps, the window still open; and on every kind of page drawn from the set it
/// steps, the status saying nothing, and Arrange shows the scene that went or came back.
#[test]
fn undo_steps_the_set_on_its_own_pages_alone_and_says_nothing() {
    for (dialog, open) in DIALOGS {
        let mut reader = changed_set();
        open(&mut reader);
        assert!(reader.is_subwindow_open(), "{dialog} opens");
        let behind = UiSetBehind::of(&reader);
        for key in [UNDO_KEY, REDO_KEY] {
            reader.press(key);
            assert_eq!(UiSetBehind::of(&reader), behind, "{key:?} over {dialog}");
        }
    }
    for (settings, open) in SETTINGS_WINDOWS {
        let mut reader = changed_set();
        open(&mut reader);
        for key in [UNDO_KEY, REDO_KEY] {
            let before = setlist(&reader);
            reader.press(key);
            assert_ne!(setlist(&reader), before, "{key:?} over {settings} steps the set");
            assert!(reader.is_subwindow_open(), "{settings} stays open");
        }
    }
    let changed = changed_set().into_window();
    let set = Document::new(changed.session.document.setlist().clone(), None);
    let pages = [PageAddress::Arrange].into_iter().chain(address_of_each_kind(&set));
    for page in pages {
        let mut window = changed_set().into_window();
        assert!(page == PageAddress::Arrange || window.open(page.clone()), "{page:?} opens");
        let mut reader = UiDescriptionReader::of(window);
        for key in [UNDO_KEY, REDO_KEY] {
            let (before, scenes) = (setlist(&reader), reader.scene_names());
            reader.press(key);
            assert_ne!(setlist(&reader), before, "{key:?} on {page:?} steps the set");
            assert_eq!(status(&reader), "", "{key:?} on {page:?} says nothing");
            let is_shown = reader.scene_names() != scenes;
            assert!(page != PageAddress::Arrange || is_shown, "Arrange shows what {key:?} changed");
        }
    }
}
