// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and Redo where a person fills in an object before it changes the set, on the song wizard's page and in the
//! Import MIDI dialog: they step back and forward through the choices made there, the field changed shown under the
//! cursor, and never reach the set behind them; and on every other page the set's undo says what it changed, while no
//! dialog lets it through.

use std::path::Path;

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{BLUES, PUNK};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::importing::{
    MSG_IMPORT_AS_TRACKS, MSG_IMPORT_CHORDS, MSG_IMPORT_LONGEST, MSG_IMPORT_SONG_NAME,
};
use llamatron_strings::labels::PageName;
use llamatron_strings::synths::MSG_PLAYS_LABEL;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_NEW_SONG_ROW;
use llamatron_strings::{labels, messages, named};

use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::testing::constants::{
    EVERY_DIALOG_FOLDER, JUMP_KEY, MUNGE_KEY, NEW_SONG, REDO_KEY, TEST_SCENE, TEST_SET, TEST_TRACK,
    UNDO_FOLDER, UNDO_KEY,
};
use crate::testing::live_pages::address_of_each_kind;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::tests::import_midi::{chosen, move_to_field, open_import};
use crate::window::tests::path::test_names::PATTERN;
use crate::window::tests::song_wizard::{
    apply, is_on_arrange, named_song, open_picker, raise_tempo, setlist, show_tab, value, NAME_KEY,
    SONG_WIZARD_KEY, STEP_DOWN, STEP_UP, TABS,
};

/// The other key of Redo.
const REDO_KEY_ON_MAC: Key = Key::ShiftCommand('z');
/// A tempo typed a digit at a time, another typed in the box, and a drag along a gauge, up and back down short of
/// where it began, as shares of its width.
const TYPED_TEMPO: &str = "93";
const BOXED_TEMPO: &str = "141";
const DRAG: [f64; 4] = [0.2, 0.8, 0.6, 0.6];
/// The same drag brought back to where it began, then on again.
const DRAG_THERE_BACK_AND_ON: [f64; 5] = [0.2, 0.8, 0.2, 0.7, 0.7];
/// A digit typed and then undone, and how often a key is pressed where there is one step: once for it, then for none.
const UNDONE_DIGIT: Key = Key::Character('9');
const PRESSES_PAST_THE_STEP: usize = 3;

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

/// The song wizard opened over such a set.
fn wizard() -> UiDescriptionReader {
    let mut reader = changed_set();
    reader.press(SONG_WIZARD_KEY);
    assert_eq!(reader.tab_titles(), TABS);
    reader
}

fn status(reader: &UiDescriptionReader) -> String {
    reader.status().map(|status| status.text.clone()).unwrap_or_default()
}

/// A status naming what an undo or a redo changed.
fn said(message: &str, what: &str) -> String {
    named(message, &[(fill::WHAT, what.into())])
}

/// A field as the wizard shows it: its tab, its label, its value, where that comes from, and its control, which says
/// whether a switch is on.
pub(super) type UiShownField = (TabName, String, String, Option<String>, UiFieldControl);

/// Every field the tab shows.
fn fields_shown(reader: &UiDescriptionReader) -> Vec<UiShownField> {
    let details = reader.details().expect("the wizard's page is shown");
    let tab = details.chosen_tab().and_then(|tab| tab.name).expect("the tab has a name");
    let shown = |field: &UiFieldDescription| {
        let (label, value) = (field.label.clone(), field.value_text.clone());
        (tab, label, value, field.source_text.clone(), field.control.clone())
    };
    details.fields().map(shown).collect()
}

/// Every field of every tab of the wizard, those beside each item of a tab that lists items among them.
pub(super) fn every_field(reader: &mut UiDescriptionReader) -> Vec<UiShownField> {
    let shown = reader.chosen_tab().expect("the wizard shows a tab").to_string();
    let mut fields = Vec::new();
    for title in TABS {
        show_tab(reader, title);
        let items = reader.tab_items();
        if items.is_empty() {
            fields.extend(fields_shown(reader));
        }
        for item in items {
            assert!(reader.click_tab_item(&item), "{item}");
            fields.extend(fields_shown(reader));
        }
    }
    show_tab(reader, &shown);
    fields
}

/// Whether the window offers Undo and Redo, each lit where it can be used.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiOfferedSteps {
    undo: Availability,
    redo: Availability,
}

const NO_STEP: UiOfferedSteps =
    UiOfferedSteps { undo: Availability::Disabled, redo: Availability::Disabled };
const UNDO_ALONE: UiOfferedSteps = UiOfferedSteps { undo: Availability::Enabled, ..NO_STEP };
const REDO_ALONE: UiOfferedSteps = UiOfferedSteps { redo: Availability::Enabled, ..NO_STEP };
const BOTH_STEPS: UiOfferedSteps = UiOfferedSteps { redo: Availability::Enabled, ..UNDO_ALONE };

fn offered(reader: &UiDescriptionReader) -> UiOfferedSteps {
    let window = reader.window();
    UiOfferedSteps {
        undo: window.availability(Command::Undo),
        redo: window.availability(Command::Redo),
    }
}

/// The last row of a field's picker chosen, another than the value shown.
pub(super) fn choose_last(reader: &mut UiDescriptionReader, label: &str) {
    let before = value(reader, label);
    let rows = open_picker(reader, label);
    let last = rows.last().expect("the picker offers its choices").clone();
    assert!(reader.click_subwindow_row(&last));
    assert_ne!(value(reader, label), before, "another {label} is chosen");
}

/// Another Energy curve than the one shown, chosen on the Form tab.
fn choose_curve(reader: &mut UiDescriptionReader) {
    show_tab(reader, labels::MSG_WIZARD_FORM_TAB);
    choose_last(reader, labels::MSG_WIZARD_ENERGY_CURVE_LABEL);
}

/// Contrast, a gauge of the song's own panel on the Form tab, dragged through places along it.
fn drag_contrast(reader: &mut UiDescriptionReader, places: &[f64]) {
    show_tab(reader, labels::MSG_WIZARD_FORM_TAB);
    assert!(reader.click_tab_item(labels::MSG_WIZARD_SONG_NODE));
    assert!(reader.drag(labels::MSG_WIZARD_CONTRAST_LABEL, places));
}

/// Tempo raised, then an Energy curve chosen on another tab: each Ctrl+Z puts the last back and each redo brings it
/// again, on the tab the field stands on, the cursor on it and the status naming it.
#[test]
fn undo_puts_the_wizards_last_choice_back_and_redo_brings_it_again() {
    let mut reader = wizard();
    let (tempo, curve) = (labels::MSG_TEMPO_LABEL, labels::MSG_WIZARD_ENERGY_CURVE_LABEL);
    let behind = UiSetBehind::of(&reader);
    let first_tempo = value(&reader, tempo);
    raise_tempo(&mut reader);
    let raised = value(&reader, tempo);
    show_tab(&mut reader, labels::MSG_WIZARD_FORM_TAB);
    let first_curve = value(&reader, curve);
    choose_curve(&mut reader);
    let other_curve = value(&reader, curve);

    let steps = [
        (UNDO_KEY, messages::MSG_UNDONE, curve, &first_curve),
        (UNDO_KEY, messages::MSG_UNDONE, tempo, &first_tempo),
        (REDO_KEY, messages::MSG_RESTORED, tempo, &raised),
        (REDO_KEY_ON_MAC, messages::MSG_RESTORED, curve, &other_curve),
    ];
    for (key, message, label, shown) in steps {
        reader.press(key);
        assert_eq!(&value(&reader, label), shown, "{label} after {key:?}");
        assert_eq!(reader.cursor_name().as_deref(), Some(label), "the cursor shows the field");
        assert_eq!(status(&reader), said(message, label));
        assert_eq!(UiSetBehind::of(&reader), behind, "{key:?} never reaches the set");
    }
}

/// A way a person changes a choice of the wizard.
type UiChoosing = (&'static str, fn(&mut UiDescriptionReader));

/// Every way: a key, digits typed, a value typed in the box, a drag, a picker, a switch, `Bksp`, the name given with N,
/// and another subgenre and genre.
const CHOOSINGS: [UiChoosing; 11] = [
    ("[ on Key", |reader| {
        assert!(reader.move_to(labels::MSG_WIZARD_KEY_LABEL));
        reader.press(STEP_DOWN);
    }),
    ("digits on Tempo", |reader| {
        assert!(reader.move_to(labels::MSG_TEMPO_LABEL));
        for digit in TYPED_TEMPO.chars() {
            reader.press(Key::Character(digit));
        }
        assert_eq!(value(reader, labels::MSG_TEMPO_LABEL), TYPED_TEMPO);
    }),
    ("Tempo typed in its box", |reader| {
        assert!(reader.move_to(labels::MSG_TEMPO_LABEL));
        reader.press(Key::Enter);
        assert!(reader.type_in_box(BOXED_TEMPO));
        reader.press(Key::Enter);
        assert_eq!(value(reader, labels::MSG_TEMPO_LABEL), BOXED_TEMPO);
    }),
    ("Contrast dragged", |reader| drag_contrast(reader, &DRAG)),
    ("Contrast dragged back to where it was, and on", |reader| {
        drag_contrast(reader, &DRAG_THERE_BACK_AND_ON);
    }),
    ("a Scale picked", |reader| choose_last(reader, labels::MSG_SCALE_LABEL)),
    ("a player left out", |reader| {
        show_tab(reader, labels::MSG_WIZARD_BAND_TAB);
        assert!(reader.move_to(MSG_PLAYS_LABEL));
        reader.press(Key::Space);
    }),
    ("Bksp on Tempo", |reader| {
        assert!(reader.move_to(labels::MSG_TEMPO_LABEL));
        reader.press(Key::Backspace);
    }),
    ("the name given with N", |reader| {
        reader.press(NAME_KEY);
        assert!(reader.type_in_box(NEW_SONG));
        reader.press(Key::Enter);
        assert_eq!(named_song(reader), NEW_SONG);
    }),
    ("another subgenre", |reader| {
        open_picker(reader, labels::MSG_SUBGENRE_LABEL);
        assert!(reader.click_subwindow_row(PUNK));
    }),
    ("another genre", |reader| {
        open_picker(reader, labels::MSG_GENRE_LABEL);
        assert!(reader.click_subwindow_row(BLUES));
    }),
];

/// Each way a choice changes is one step: after others made before it, one undo brings back every field of every tab as it
/// was, another genre's and subgenre's included, which start the choices again, and one redo brings the change again.
#[test]
fn every_way_a_choice_changes_is_one_step_of_it() {
    for (way, change) in CHOOSINGS {
        let mut reader = wizard();
        raise_tempo(&mut reader);
        choose_curve(&mut reader);
        show_tab(&mut reader, labels::MSG_WIZARD_GENRE_TAB);
        let (behind, before) = (UiSetBehind::of(&reader), every_field(&mut reader));
        change(&mut reader);
        let after = every_field(&mut reader);
        assert_ne!(after, before, "{way} changes a field");
        reader.press(UNDO_KEY);
        assert_eq!(every_field(&mut reader), before, "one undo takes back {way}");
        reader.press(REDO_KEY);
        assert_eq!(every_field(&mut reader), after, "one redo brings back {way}");
        assert_eq!(UiSetBehind::of(&reader), behind, "{way} never reaches the set");
    }
}

/// A choice made again as it stands, such as the genre shown picked again, is no step: one undo takes back the change
/// before it.
#[test]
fn a_choice_made_again_as_it_stands_is_no_step() {
    let mut reader = wizard();
    let first = value(&reader, labels::MSG_TEMPO_LABEL);
    raise_tempo(&mut reader);
    let shown = value(&reader, labels::MSG_GENRE_LABEL);
    open_picker(&mut reader, labels::MSG_GENRE_LABEL);
    assert!(reader.click_subwindow_row(&shown));
    reader.press(Key::Backspace);
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader, labels::MSG_TEMPO_LABEL), first);
    assert_eq!(offered(&reader), REDO_ALONE, "nothing more to undo");
}

/// An undo takes back one edit and shows the song it was made in: a tempo raised in a song opened after an edit of
/// another is undone there, the song still open; and an edit undone comes back by a redo after another song was opened
/// and its tempo answered as it was.
#[test]
fn undo_takes_back_an_edit_in_the_song_it_was_made_in() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongSettings));
    let first = value(&reader, labels::MSG_SONG_TAB);
    open_picker(&mut reader, labels::MSG_SONG_TAB);
    assert!(reader.click_subwindow_row(MSG_WINDOW_NEW_SONG_ROW));
    assert!(reader.type_in_box(NEW_SONG));
    reader.press(Key::Enter);
    raise_tempo(&mut reader);
    turn_to(&mut reader, &first);
    let tempo = value(&reader, labels::MSG_TEMPO_LABEL);
    raise_tempo(&mut reader);
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader, labels::MSG_SONG_TAB), first, "the song edited stays open");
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

/// A song of the set opened from the Song tab's choice.
fn turn_to(reader: &mut UiDescriptionReader, song: &str) {
    open_picker(reader, labels::MSG_SONG_TAB);
    assert!(reader.click_subwindow_row(song), "the choice lists {song}");
    assert_eq!(value(reader, labels::MSG_SONG_TAB), song);
}

/// Digits typed after an undo start a number of their own, one step of its own, and never join the one undone: in the
/// wizard, and on the song's page, which changes the set.
#[test]
fn digits_typed_after_an_undo_start_a_number_of_their_own() {
    let mut song = changed_set();
    song.send(choose(Command::SongSettings));
    for mut reader in [wizard(), song] {
        let tempo = labels::MSG_TEMPO_LABEL;
        raise_tempo(&mut reader);
        let raised = value(&reader, tempo);
        reader.press(UNDONE_DIGIT);
        reader.press(UNDO_KEY);
        assert_eq!(value(&reader, tempo), raised);
        for digit in TYPED_TEMPO.chars() {
            reader.press(Key::Character(digit));
        }
        assert!(value(&reader, tempo).starts_with(TYPED_TEMPO), "{}", value(&reader, tempo));
        reader.press(UNDO_KEY);
        assert_eq!(value(&reader, tempo), raised, "one undo takes the new number back");
    }
}

/// With nothing left to undo in the wizard Undo is shown as unavailable and its key changes nothing, in the wizard or in
/// the set, and so with Redo; the set's own steps are there again once the wizard is left.
#[test]
fn with_nothing_left_in_the_wizard_undo_and_redo_are_unavailable_and_change_nothing() {
    let mut reader = wizard();
    let behind = UiSetBehind::of(&reader);
    let untouched = every_field(&mut reader);
    assert_eq!(offered(&reader), NO_STEP, "an untouched wizard has no step");
    raise_tempo(&mut reader);
    let raised = every_field(&mut reader);
    assert_eq!(offered(&reader), UNDO_ALONE);
    for (key, fields, left) in [
        (UNDO_KEY, &untouched, REDO_ALONE),
        (REDO_KEY, &raised, UNDO_ALONE),
        (UNDO_KEY, &untouched, REDO_ALONE),
    ] {
        for _ in 0..PRESSES_PAST_THE_STEP {
            reader.press(key);
        }
        assert_eq!(&every_field(&mut reader), fields, "{key:?} changes nothing more");
        assert_eq!(offered(&reader), left, "after {key:?}");
        let window = reader.window();
        assert_eq!(window.can_act(Command::Undo), left == UNDO_ALONE, "the menu's");
        assert_eq!(UiSetBehind::of(&reader), behind, "{key:?} never reaches the set");
    }
    // Every choice taken back, nothing is asked.
    reader.press(Key::Escape);
    assert!(is_on_arrange(&reader), "the wizard closes unasked");
    assert_eq!(UiSetBehind::of(&reader), behind);
    reader.press(UNDO_KEY);
    assert_ne!(setlist(&reader), behind.set, "on Arrange the set's own step is taken back");
}

/// After Apply one Ctrl+Z takes the whole song out and Ctrl+Y puts it back, and a wizard opened again starts with no
/// steps, as after leaving one by its question.
#[test]
fn the_wizards_steps_are_gone_once_it_is_applied_or_left() {
    let mut reader = wizard();
    let before = setlist(&reader);
    raise_tempo(&mut reader);
    choose_curve(&mut reader);
    apply(&mut reader);
    let applied = setlist(&reader);
    assert_ne!(applied, before);
    reader.press(UNDO_KEY);
    assert_eq!(setlist(&reader), before, "one undo takes the whole song out");
    reader.press(REDO_KEY);
    assert_eq!(setlist(&reader), applied, "one redo puts it back");

    reader.press(SONG_WIZARD_KEY);
    assert_eq!(offered(&reader), NO_STEP, "a new wizard after Apply");
    raise_tempo(&mut reader);
    reader.press(Key::Escape);
    assert_eq!(reader.subwindow_title(), Some(messages::MSG_WIZARD_CLOSE_QUESTION));
    reader.press(Key::Enter);
    reader.press(SONG_WIZARD_KEY);
    assert_eq!(offered(&reader), NO_STEP, "a new wizard after leaving one");
    assert_eq!(setlist(&reader), applied);
}

/// Another page opened over the wizard undoes the set, as it does elsewhere, and the wizard shown again has its choices
/// and its steps as they were.
#[test]
fn a_page_over_the_wizard_undoes_the_set_and_leaves_the_wizards_steps() {
    let mut reader = wizard();
    raise_tempo(&mut reader);
    choose_curve(&mut reader);
    reader.press(UNDO_KEY);
    let (before, fields, offers) = (setlist(&reader), every_field(&mut reader), offered(&reader));
    assert_eq!(offers, BOTH_STEPS);
    assert!(reader.click_mode(PageName::PATTERNS));
    assert!(reader.click(PATTERN, UiClickCount::Double));
    reader.press(UNDO_KEY);
    assert_ne!(setlist(&reader), before, "the set's last change is taken back");
    reader.press(REDO_KEY);
    assert_eq!(setlist(&reader), before);
    reader.press(Key::Escape);
    assert_eq!(reader.tab_titles(), TABS, "the wizard is shown again");
    assert_eq!(every_field(&mut reader), fields);
    assert_eq!(offered(&reader), offers);
    reader.press(REDO_KEY);
    assert_ne!(every_field(&mut reader), fields, "its own redo brings the Energy curve again");
    assert_eq!(setlist(&reader), before);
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

/// Every kind of dialog: a question, a text's box, a field's dropdown, a picker, Help, a notice, the Chord dialog, the
/// Keyswitch dialog, a Keyswitch Map, an import with a choice made, and the wizard's own question.
const DIALOGS: [UiDialogOpening; 11] = [
    ("a question", |reader| {
        assert!(reader.click(TEST_SCENE, UiClickCount::Single));
        reader.press(Key::Backspace);
    }),
    ("a box", |reader| {
        reader.press(SONG_WIZARD_KEY);
        reader.press(NAME_KEY);
    }),
    ("a dropdown", |reader| {
        assert!(reader.click(TEST_SCENE, UiClickCount::Double));
        assert!(reader.click(labels::MSG_GROOVE_LABEL, UiClickCount::Single));
    }),
    ("a picker", |reader| {
        open_pattern(reader);
        reader.press(MUNGE_KEY);
    }),
    ("Help", |reader| {
        reader.press(Key::F1);
    }),
    ("a notice", |reader| {
        reader.send(choose(Command::ImportMidi));
        reader.send(chosen(Path::new(TEST_SET)));
    }),
    ("the Chord dialog", |reader| {
        open_pattern(reader);
        reader.press(Key::Character('h'));
    }),
    ("the Keyswitch dialog", |reader| {
        open_pattern(reader);
        reader.press(Key::Character('k'));
    }),
    ("a Keyswitch Map", |reader| {
        assert!(reader.open_instrument(TEST_TRACK));
        reader.send(choose(Command::KeyswitchMap));
    }),
    ("an import", |reader| {
        open_import(reader, EVERY_DIALOG_FOLDER);
        move_to_field(reader, MSG_IMPORT_CHORDS);
        reader.press(Key::Space);
    }),
    ("the wizard's question", |reader| {
        reader.press(SONG_WIZARD_KEY);
        raise_tempo(reader);
        reader.press(Key::Escape);
    }),
];

/// Ctrl+Z and Ctrl+Y after changes of the set made elsewhere: over every kind of dialog the set stays as it is; on every
/// kind of page drawn from the set the status says what was changed; and on the wizard's nothing changes.
#[test]
fn undo_never_changes_the_set_where_what_is_shown_does_not_say_so() {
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
    let changed = changed_set().into_window();
    let set = Document::new(changed.session.document.setlist().clone(), None);
    let pages = [PageAddress::Arrange].into_iter().chain(address_of_each_kind(&set));
    for page in pages {
        let mut window = changed_set().into_window();
        assert!(page == PageAddress::Arrange || window.open(page.clone()), "{page:?} opens");
        let mut reader = UiDescriptionReader::of(window);
        for (key, message) in [(UNDO_KEY, messages::MSG_UNDONE), (REDO_KEY, messages::MSG_RESTORED)]
        {
            let before = setlist(&reader);
            reader.press(key);
            assert_ne!(setlist(&reader), before, "{key:?} on {page:?} steps the set");
            let lead = message.split('{').next().unwrap_or_default();
            assert!(status(&reader).starts_with(lead), "{page:?} says {:?}", status(&reader));
        }
    }
    let mut reader = wizard();
    let (behind, page) = (UiSetBehind::of(&reader), every_field(&mut reader));
    for key in [UNDO_KEY, REDO_KEY] {
        reader.press(key);
        assert_eq!(UiSetBehind::of(&reader), behind, "{key:?} on the wizard's page");
        assert_eq!(every_field(&mut reader), page);
    }
}
