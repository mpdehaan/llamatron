// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the song wizard's page as a person uses it: its fields found by their labels, the choices kept by the page
//! until Apply, and Apply adding one song as one undo step.

use llamatron_names::{fill, keys};
use llamatron_strings::song_wizard::MSG_WIZARD_CHORDS_TRACK;
use llamatron_strings::{labels, marks, messages, named};
use llamatron_wizard::genres::SUBGENRES;

use crate::keybindings::{
    ArrangePage as ArrangeKeys, ChoiceDialog as ChoiceKeys, FieldPage as FieldKeys,
    Page as PageKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{
    go_down_to, go_right_to, go_to, go_up_to, press, turn_to_tab, Screen,
};

/// What a value given by the subgenre is marked with after it.
fn subgenre_mark() -> String {
    let marked = named(marks::MSG_FROM_SUBGENRE_SHOWN, &[(fill::VALUE, "".into())]);
    marked.trim().to_string()
}

/// The value beside a label on the cursor's row, without the mark of a field that opens a picker.
fn shown(tracker: &Tracker, label: &str) -> String {
    let value = Screen::of(tracker)
        .value_at_cursor(label)
        .unwrap_or_default();
    value
        .trim_end_matches(marks::MSG_PICKER_MARK)
        .trim()
        .to_string()
}

fn song_names(tracker: &Tracker) -> Vec<String> {
    let setlist = tracker.app.document.setlist();
    setlist
        .song_names()
        .into_iter()
        .map(str::to_string)
        .collect()
}

fn on_tempo(tracker: &mut Tracker) {
    go_to(tracker, &[labels::MSG_GENRE_LABEL]);
    go_right_to(tracker, labels::MSG_TEMPO_LABEL);
}

#[test]
fn w_on_the_main_screen_opens_the_wizard_on_its_genre_tab_with_every_field() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let chosen = Screen::of(&tracker).chosen_tab();
    assert_eq!(chosen.as_deref(), Some(labels::MSG_WIZARD_GENRE_TAB));
    let left_column = [
        labels::MSG_GENRE_LABEL,
        labels::MSG_SUBGENRE_LABEL,
        labels::MSG_SCALE_LABEL,
        labels::MSG_WIZARD_KEY_LABEL,
    ];
    for label in left_column {
        go_to(&mut tracker, &[label]);
    }
    let presets = SUBGENRES[0];
    go_to(&mut tracker, &[labels::MSG_SUBGENRE_LABEL]);
    assert_eq!(shown(&tracker, labels::MSG_SUBGENRE_LABEL), presets.name);
    on_tempo(&mut tracker);
    go_down_to(&mut tracker, labels::MSG_NAME_LABEL);
    assert_eq!(shown(&tracker, labels::MSG_NAME_LABEL), presets.name);
}

#[test]
fn stepping_the_tempo_makes_it_the_songs_own_and_bksp_gives_it_back_to_the_subgenre() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let set_before = tracker.app.document.setlist().to_data();
    let mark = subgenre_mark();
    on_tempo(&mut tracker);
    let drawn = shown(&tracker, labels::MSG_TEMPO_LABEL);
    assert!(drawn.ends_with(&mark), "{drawn}");
    let drawn_tempo: i64 = drawn.trim_end_matches(&mark).trim().parse().unwrap();
    let band = &SUBGENRES[0].tempo;
    let range = named(
        labels::MSG_WIZARD_TEMPO_RANGE,
        &[
            (fill::LOWEST, band.slowest.into()),
            (fill::HIGHEST, band.fastest.into()),
        ],
    );
    assert!(Screen::of(&tracker).shows(&range));
    press(&mut tracker, &FieldKeys::MORE);
    let one_faster = drawn_tempo + 1;
    assert_eq!(
        shown(&tracker, labels::MSG_TEMPO_LABEL),
        one_faster.to_string()
    );
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(shown(&tracker, labels::MSG_TEMPO_LABEL), drawn);
    assert_eq!(tracker.app.document.setlist().to_data(), set_before);
}

#[test]
fn a_stepped_key_is_given_back_to_the_subgenre_by_bksp_or_by_picking_the_marked_choice() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let mark = subgenre_mark();
    let label = labels::MSG_WIZARD_KEY_LABEL;
    go_to(&mut tracker, &[label]);
    let drawn = shown(&tracker, label);
    assert!(drawn.ends_with(&mark), "{drawn}");
    press(&mut tracker, &FieldKeys::MORE);
    assert!(!shown(&tracker, label).ends_with(&mark));
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(shown(&tracker, label), drawn);
    press(&mut tracker, &FieldKeys::MORE);
    press(&mut tracker, &FieldKeys::ENTER);
    go_up_to(&mut tracker, &drawn);
    press(&mut tracker, &ChoiceKeys::CHOOSE);
    assert_eq!(shown(&tracker, label), drawn);
}

#[test]
fn another_take_says_it_drew_the_song_again() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    turn_to_tab(
        &mut tracker,
        keys::PAGEDOWN,
        labels::MSG_WIZARD_COMPOSITION_TAB,
    );
    go_to(&mut tracker, &[labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON]);
    press(&mut tracker, &FieldKeys::ENTER);
    assert_eq!(
        Screen::of(&tracker).status(),
        messages::MSG_WIZARD_ANOTHER_TAKE
    );
}

#[test]
fn apply_adds_one_song_as_one_undo_step_and_shows_it_on_arrange() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let songs_before = song_names(&tracker);
    let name = SUBGENRES[0].name;
    turn_to_tab(&mut tracker, keys::PAGEDOWN, labels::MSG_WIZARD_APPLY_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_APPLY_BUTTON]);
    press(&mut tracker, &FieldKeys::ENTER);
    tracker.process_requests();
    let mut songs_after = songs_before.clone();
    songs_after.push(name.to_string());
    assert_eq!(song_names(&tracker), songs_after);
    assert_eq!(tracker.app.document.current_song_name(), name);
    let screen = Screen::of(&tracker);
    assert!(screen.has_key(&ArrangeKeys::SCENE_SETTINGS));
    assert!(screen.shows(MSG_WIZARD_CHORDS_TRACK));
    let added = named(
        messages::MSG_WIZARD_SONG_ADDED,
        &[(fill::NAME, name.into())],
    );
    assert_eq!(screen.status(), added);
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(song_names(&tracker), songs_before);
}

#[test]
fn n_asks_for_the_songs_name() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let name = SUBGENRES[0].name;
    press(&mut tracker, &FieldKeys::RENAME);
    let title = named(
        messages::MSG_RENAME_SONG_PROMPT,
        &[(fill::NAME, name.into())],
    );
    assert_eq!(Screen::of(&tracker).dialog_title(), Some(title));
}
