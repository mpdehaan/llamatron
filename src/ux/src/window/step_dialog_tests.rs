// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs of a pattern's step, as a person opens and answers them on the wizard's song: H on the Roll opens the
//! Chord dialog on the note under the cursor, the step following each change and heard with Audition notes on, OK
//! keeping the chord as one undo step and
//! ESC putting it back; a click flips a tension and opens a Borrow scale row's fly-out, which ESC closes alone, and one
//! click on a fly-out's row borrows it; K opens the Keyswitch dialog, a click flipping a slot; a double click flips a
//! tension or a slot once; and the Chord dialog keeps its size as its values change.

use llamatron_core::data::Data;
use llamatron_drawing::chord_dialog::FLYOUT_TITLE_LINES;
use llamatron_model::commands::action::DialogAnswer;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{PatternRowWords, CHORD_SYMBOLS};
use llamatron_model::objects::pattern::notes::value;
use llamatron_playback::realtime::preview::PreviewSource;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::commands::host::CommandHost as _;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_strings::text::marks::{MSG_FIELD_TOGGLE_OFF, MSG_TOGGLE_ON};

use super::pattern_edits_tests::press;
use super::roll_keys_tests::{is_heard, on_roll, on_roll_auditioning, AUDITION_OFF, AUDITION_ON};
use super::tests::{choose, settle, WAIT_STEP, WAIT_STEPS};
use super::*;
use crate::description::page::UiPageDescription;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::window::input::{
    UiClickCount, UiGridCell, UiPointerButton, UiPointerPress, UiUserInput,
};

/// The web engine's names of the keys the tests press.
const DOWN_KEY: Key = Key::Down;
const ENTER_KEY: Key = Key::Enter;
const ESCAPE_KEY: Key = Key::Escape;
/// The key that listens to the pattern.
const LISTEN_KEY: Key = Key::Character('l');
/// The key that opens the Keyswitch dialog.
const KEYSWITCH_KEY: Key = Key::Character('k');
/// Where the Quality list draws its second row, the first chord symbol's, on a step with none.
const SECOND_QUALITY: UiGridCell = UiGridCell::new(2, 2);

/// The keys this file presses, each by what it does here.
const CHORD_KEY: Key = Key::Character('h');
/// The text the fly-out's title begins with.
const FLYOUT_TITLE: &str = "Scale: ";
/// What a Borrow scale row whose fly-out is closed begins with.
const CLOSED_CATEGORY: &str = "[ ";

/// The open dialog's drawing's target and lines.
fn dialog_drawing(window: &mut UiWindow) -> Option<(UiTargetId, Vec<String>)> {
    let _ = window.description();
    let UiSubwindowDescription::Open { look, .. } = &window.subwindow() else { return None };
    let UiPageDescription::Details(details) = look.as_ref() else { return None };
    let grid = details.grid.as_ref()?;
    Some((grid.target?, grid.drawing.lines.clone()))
}

/// The line and column of the first character of a text in the open dialog's drawing, from a column on.
fn found_in_dialog(window: &mut UiWindow, text: &str, from: usize) -> UiGridCell {
    let (_, lines) = dialog_drawing(window).expect("a dialog");
    let found = (0..).zip(&lines).find_map(|(line, drawn)| {
        let tail: String = drawn.chars().skip(from).collect();
        let column = tail.find(text).map(|at| from + tail[..at].chars().count())?;
        Some(UiGridCell::new(line, u32::try_from(column).ok()?))
    });
    found.unwrap_or_else(|| panic!("the dialog draws {text:?}: {lines:#?}"))
}

/// A click on a character of the open dialog's drawing.
fn click_in_dialog(window: &mut UiWindow, cell: UiGridCell) {
    press_in_dialog(window, cell, UiClickCount::Single);
}

/// A double click on a character of the open dialog's drawing, as a person makes it: a click, then a second one.
fn double_click_in_dialog(window: &mut UiWindow, cell: UiGridCell) {
    press_in_dialog(window, cell, UiClickCount::Single);
    press_in_dialog(window, cell, UiClickCount::Double);
}

/// A press of the main button, once or twice, on a character of the open dialog's drawing.
fn press_in_dialog(window: &mut UiWindow, cell: UiGridCell, clicks: UiClickCount) {
    let (target, _) = dialog_drawing(window).expect("a dialog");
    let button = UiPointerButton::Main;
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

/// A chord chosen in the Chord dialog writes the step's chord, which is heard once while Audition notes is on and
/// written silently while it is off (3484 A).
#[test]
fn a_chord_chosen_in_the_chord_dialog_is_heard_once_only_with_audition_notes_on() {
    let is_chosen_heard = |auditions: bool| {
        let mut window = on_roll_auditioning(auditions);
        press(&mut window, &[CHORD_KEY]);
        assert_eq!(is_heard(&mut window), auditions, "the note H put");
        let (name, step) = roll_note(&window);
        press(&mut window, &[DOWN_KEY]);
        assert_eq!(chord_at(&window, &name, step), Some(Data::text(CHORD_SYMBOLS[0])), "chosen");
        is_heard(&mut window)
    };
    assert!(is_chosen_heard(AUDITION_ON), "heard with Audition notes on");
    assert!(!is_chosen_heard(AUDITION_OFF), "silent with Audition notes off");
}

#[test]
fn ok_keeps_the_chord_chosen_as_one_undo_step() {
    let mut window = on_roll();
    press(&mut window, &[CHORD_KEY]);
    let (name, step) = roll_note(&window);
    let before = window.session.document.setlist().clone();
    press(&mut window, &[DOWN_KEY, DOWN_KEY]);
    window.answer_dialog(DialogAnswer::Yes);
    assert!(dialog_drawing(&mut window).is_none(), "OK closes the dialog");
    assert_eq!(chord_at(&window, &name, step), Some(Data::text(CHORD_SYMBOLS[1])), "OK keeps it");
    window.session.step_history(HistoryDirection::Undo);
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
    window.answer_dialog(DialogAnswer::Yes);
    let written = row_at(&window, &name, PatternRowWords::KEYSWITCH, step);
    assert_eq!(written, Some(Data::List(vec![Data::Whole(0)])), "OK writes the slot picked");
}

/// The row of the fly-out under its title, counted from its first scale type, that the test clicks.
const FLYOUT_ROW_CLICKED: usize = 1;

/// One click on a row of a Borrow scale row's fly-out borrows that row's scale type and closes the fly-out (2554).
#[test]
fn one_click_on_a_flyout_row_borrows_its_scale_type() {
    let mut window = on_roll();
    press(&mut window, &[CHORD_KEY]);
    let (name, step) = roll_note(&window);
    let borrowed = found_in_dialog(&mut window, CLOSED_CATEGORY, 0);
    click_in_dialog(&mut window, borrowed);
    let title = found_in_dialog(&mut window, FLYOUT_TITLE, 0);
    let below = u32::try_from(FLYOUT_TITLE_LINES + FLYOUT_ROW_CLICKED).expect("a few lines");
    let line = title.line + below;
    click_in_dialog(&mut window, UiGridCell { line, ..title });
    let (_, lines) = dialog_drawing(&mut window).expect("the dialog stays open");
    assert!(!lines.iter().any(|line| line.contains(FLYOUT_TITLE)), "the fly-out closes");
    let scale = row_at(&window, &name, PatternRowWords::CHORD_SCALE, step);
    assert!(scale.is_some(), "the step borrows the scale type clicked");
}

/// The Chord dialog keeps its size as its values change: on a step with no chord, its drawing has as many lines, as
/// wide, as once a quality is chosen and the keyboard shows the chord (2566).
#[test]
fn the_chord_dialog_keeps_its_size_as_its_values_change() {
    let mut window = on_roll();
    press(&mut window, &[CHORD_KEY]);
    let size = |window: &mut UiWindow| {
        let (_, lines) = dialog_drawing(window).expect("the dialog is open");
        let widest = lines.iter().map(|line| line.chars().count()).max();
        (lines.len(), widest)
    };
    let (name, step) = roll_note(&window);
    assert_eq!(chord_at(&window, &name, step), None, "the step starts with no chord");
    let before = size(&mut window);
    click_in_dialog(&mut window, SECOND_QUALITY);
    assert!(chord_at(&window, &name, step).is_some(), "a quality is chosen");
    assert_eq!(size(&mut window), before, "the dialog keeps its size");
}

/// A double click on a tension of the Chord dialog flips it once, as one click does (2554).
#[test]
fn a_double_click_on_a_tension_flips_it_once() {
    let mut window = on_roll();
    press(&mut window, &[CHORD_KEY]);
    click_in_dialog(&mut window, SECOND_QUALITY);
    let tension = found_in_dialog(&mut window, MSG_FIELD_TOGGLE_OFF, 0);
    double_click_in_dialog(&mut window, tension);
    let (_, lines) = dialog_drawing(&mut window).expect("the dialog stays open");
    let line = &lines[tension.line as usize];
    let flipped: String = line.chars().skip(tension.column as usize).take(1).collect();
    assert_eq!(flipped, MSG_TOGGLE_ON, "a double click flips the tension once: {line:?}");
}

/// While the pattern is listened to, opening the Chord dialog, changing the chord and OK leave the listening playing,
/// and the listening takes the chord chosen once it has settled (2937).
#[test]
fn a_chord_chosen_while_listening_leaves_the_listening_playing() {
    let mut window = on_roll();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    let (name, _) = {
        press(&mut window, &[CHORD_KEY]);
        press(&mut window, &[ESCAPE_KEY]);
        roll_note(&window)
    };
    press(&mut window, &[LISTEN_KEY]);
    let listening = |window: &UiWindow| {
        matches!(
            window.session.playback.preview().playing(),
            Some(PreviewSource::Pattern(heard)) if heard.pattern == name
        )
    };
    assert!(listening(&window), "L listens to the pattern");
    press(&mut window, &[CHORD_KEY]);
    assert!(listening(&window), "opening the Chord dialog leaves the listening playing");
    press(&mut window, &[DOWN_KEY, DOWN_KEY]);
    assert!(listening(&window), "changing the chord leaves the listening playing");
    press(&mut window, &[ENTER_KEY]);
    assert!(dialog_drawing(&mut window).is_none(), "ENTER chooses the chord");
    settle(&mut window);
    for _ in 0..WAIT_STEPS {
        clock.advance(WAIT_STEP);
        window.tick();
    }
    assert!(listening(&window), "the listening goes on with the chord chosen");
    window.perform(choose(Command::Stop));
}

/// A double click on a slot of the Keyswitch dialog flips it once, as one click does (2554).
#[test]
fn a_double_click_on_a_slot_flips_it_once() {
    let mut window = on_roll();
    press(&mut window, &[KEYSWITCH_KEY]);
    let slot = found_in_dialog(&mut window, MSG_FIELD_TOGGLE_OFF, 0);
    double_click_in_dialog(&mut window, slot);
    let (_, lines) = dialog_drawing(&mut window).expect("the dialog stays open");
    assert!(
        lines[slot.line as usize].contains(MSG_TOGGLE_ON),
        "a double click flips the slot once"
    );
}
