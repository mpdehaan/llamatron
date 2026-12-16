// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs of a pattern's step, as a person opens and answers them on the wizard's song: H on the Roll opens the
//! Chord dialog on the note under the cursor, the step following each change, OK keeping the chord as one undo step and
//! ESC putting it back; a click flips a tension and opens a Borrow scale row's fly-out, which ESC closes alone; K opens
//! the Keyswitch dialog, a click flipping a slot.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{PatternRowWords, CHORD_SYMBOLS};
use llamatron_model::objects::pattern::notes::value;
use llamatron_session::input::key::Key;
use llamatron_strings::text::marks::{MSG_FIELD_TOGGLE_OFF, MSG_TOGGLE_ON};

use super::pattern_edits_tests::press;
use super::roll_keys_tests::on_roll;
use super::*;
use crate::description::page::UiPageDescription;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::window::history::UiHistoryDirection;
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};

/// The web engine's names of the keys the tests press.
const DOWN_KEY: Key = Key::Down;
const ENTER_KEY: Key = Key::Enter;
const ESCAPE_KEY: Key = Key::Escape;
/// The key that opens the Keyswitch dialog.
const KEYSWITCH_KEY: Key = Key::Character('k');
/// Where the Quality list draws its second row, the first chord symbol's, on a step with none.
const SECOND_QUALITY: UiGridCell = UiGridCell { line: 2, column: 2 };

/// The keys this file presses, each by what it does here.
const CHORD_KEY: Key = Key::Character('h');
/// The text the fly-out's title begins with.
const FLYOUT_TITLE: &str = "Scale: ";
/// What a Borrow scale row whose fly-out is closed begins with.
const CLOSED_CATEGORY: &str = "[ ";

/// The open dialog's drawing's target and lines.
fn dialog_drawing(window: &mut UiWindow) -> Option<(UiTargetId, Vec<String>)> {
    let _ = window.description();
    let UiSubwindowDescription::Open { look, .. } = &window.subwindow else { return None };
    let UiPageDescription::Details(details) = look.as_ref() else { return None };
    let grid = details.grid.as_ref()?;
    Some((grid.target?, grid.lines.clone()))
}

/// The line and column of the first character of a text in the open dialog's drawing, from a column on.
fn found_in_dialog(window: &mut UiWindow, text: &str, from: usize) -> UiGridCell {
    let (_, lines) = dialog_drawing(window).expect("a dialog");
    let found = (0..).zip(&lines).find_map(|(line, drawn)| {
        let tail: String = drawn.chars().skip(from).collect();
        let column = tail.find(text).map(|at| from + tail[..at].chars().count())?;
        Some(UiGridCell { line, column: u32::try_from(column).ok()? })
    });
    found.unwrap_or_else(|| panic!("the dialog draws {text:?}: {lines:#?}"))
}

/// A click on a character of the open dialog's drawing.
fn click_in_dialog(window: &mut UiWindow, cell: UiGridCell) {
    let (target, _) = dialog_drawing(window).expect("a dialog");
    let (button, clicks) = (UiPointerButton::Main, UiClickCount::Single);
    window.perform(UiUserInput::Pointer(UiPointerPress {
        target,
        button,
        clicks,
        cell: Some(cell),
    }));
}

/// The name of the pattern shown and the step of the note under the Roll's cursor.
fn roll_note(window: &UiWindow) -> (String, usize) {
    let document = &window.session.document;
    let shown =
        shown_pattern(document, window.session.navigation.trail().top()).expect("a pattern's page");
    let step = shown.page(document).note_place().covering.expect("a note under the cursor");
    (shown.name, step)
}

/// What a step's row holds.
fn row_at(window: &UiWindow, name: &str, row: &str, step: usize) -> Option<Data> {
    let pattern = window.session.document.setlist().pattern(name)?;
    value(pattern, row, step).cloned()
}

/// The chord symbol a step holds.
fn chord_at(window: &UiWindow, name: &str, step: usize) -> Option<Data> {
    row_at(window, name, PatternRowWords::CHORD, step)
}

#[test]
fn h_opens_the_chord_dialog_the_step_follows_each_change_and_esc_puts_it_back() {
    let mut window = on_roll();
    press(&mut window, &[CHORD_KEY]);
    let (name, step) = roll_note(&window);
    assert!(dialog_drawing(&mut window).is_some(), "H opens the Chord dialog");
    let before = chord_at(&window, &name, step);
    press(&mut window, &[DOWN_KEY]);
    assert_eq!(
        chord_at(&window, &name, step),
        Some(Data::text(CHORD_SYMBOLS[0])),
        "the step follows"
    );
    press(&mut window, &[DOWN_KEY]);
    assert_eq!(chord_at(&window, &name, step), Some(Data::text(CHORD_SYMBOLS[1])));
    press(&mut window, &[ESCAPE_KEY]);
    assert!(dialog_drawing(&mut window).is_none(), "ESC closes the dialog");
    assert_eq!(chord_at(&window, &name, step), before, "ESC puts the step's chord back");
}

#[test]
fn ok_keeps_the_chord_chosen_as_one_undo_step() {
    let mut window = on_roll();
    press(&mut window, &[CHORD_KEY]);
    let (name, step) = roll_note(&window);
    let before = window.session.document.setlist().clone();
    press(&mut window, &[DOWN_KEY, DOWN_KEY]);
    window.answer(UiAnswer::Yes);
    assert!(dialog_drawing(&mut window).is_none(), "OK closes the dialog");
    assert_eq!(chord_at(&window, &name, step), Some(Data::text(CHORD_SYMBOLS[1])), "OK keeps it");
    window.step_history(UiHistoryDirection::Undo);
    assert_eq!(
        *window.session.document.setlist(),
        before,
        "the dialog's changes are one undo step"
    );
    press(&mut window, &[CHORD_KEY, DOWN_KEY, ENTER_KEY]);
    assert_eq!(chord_at(&window, &name, step), Some(Data::text(CHORD_SYMBOLS[0])), "ENTER chooses");
}

#[test]
fn a_click_flips_a_tension_and_opens_a_borrow_scale_rows_flyout_which_esc_closes_alone() {
    let mut window = on_roll();
    press(&mut window, &[CHORD_KEY]);
    let (name, step) = roll_note(&window);
    click_in_dialog(&mut window, SECOND_QUALITY);
    assert_eq!(
        chord_at(&window, &name, step),
        Some(Data::text(CHORD_SYMBOLS[0])),
        "a click picks a quality"
    );
    let tension = found_in_dialog(&mut window, MSG_FIELD_TOGGLE_OFF, 0);
    click_in_dialog(&mut window, tension);
    let (_, lines) = dialog_drawing(&mut window).expect("the dialog stays open");
    let line = &lines[tension.line as usize];
    let flipped: String = line.chars().skip(tension.column as usize).take(1).collect();
    assert_eq!(flipped, MSG_TOGGLE_ON, "a click on a tension flips it: {line:?}");
    assert!(row_at(&window, &name, PatternRowWords::TENSION, step).is_some(), "the step follows");
    let borrowed = found_in_dialog(&mut window, CLOSED_CATEGORY, 0);
    click_in_dialog(&mut window, borrowed);
    let (_, lines) = dialog_drawing(&mut window).expect("the dialog stays open");
    assert!(
        lines.iter().any(|line| line.contains(FLYOUT_TITLE)),
        "a click opens the fly-out: {lines:#?}"
    );
    press(&mut window, &[ESCAPE_KEY]);
    let (_, lines) = dialog_drawing(&mut window).expect("ESC closes the fly-out alone");
    assert!(!lines.iter().any(|line| line.contains(FLYOUT_TITLE)), "the fly-out is closed");
    press(&mut window, &[ESCAPE_KEY]);
    assert!(dialog_drawing(&mut window).is_none());
    assert_eq!(chord_at(&window, &name, step), None, "ESC puts the step back");
}

#[test]
fn k_opens_the_keyswitch_dialog_a_click_flips_a_slot_and_ok_writes_it() {
    let mut window = on_roll();
    press(&mut window, &[KEYSWITCH_KEY]);
    let (name, step) = roll_note(&window);
    let slot = found_in_dialog(&mut window, MSG_FIELD_TOGGLE_OFF, 0);
    click_in_dialog(&mut window, slot);
    let (_, lines) = dialog_drawing(&mut window).expect("the dialog stays open");
    assert!(lines[slot.line as usize].contains(MSG_TOGGLE_ON), "a click flips the slot");
    press(&mut window, &[ESCAPE_KEY]);
    assert_eq!(
        row_at(&window, &name, PatternRowWords::KEYSWITCH, step),
        None,
        "ESC writes nothing"
    );
    press(&mut window, &[KEYSWITCH_KEY]);
    click_in_dialog(&mut window, slot);
    window.answer(UiAnswer::Yes);
    let written = row_at(&window, &name, PatternRowWords::KEYSWITCH, step);
    assert_eq!(written, Some(Data::List(vec![Data::Whole(0)])), "OK writes the slot picked");
}
