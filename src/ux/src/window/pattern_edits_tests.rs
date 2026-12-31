// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's whole-pattern edits by keys on the wizard's song: every manipulation, compared with the
//! session's own, and Steps and Load over, each read back from the set and undone as one step.

use std::slice::from_ref;

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::Document;
use llamatron_model::commands::dialog::{Answer, Dialog, DialogInput};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::manipulation_table::{
    Manipulation, ManipulationInput, MANIPULATIONS,
};
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::whole_pattern::{patterns_to_load_over, WholePattern};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::uses::clips_playing;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::labels::{ManipulationLabel, ManipulationTabLabel};
use llamatron_strings::text::window::MSG_WINDOW_ROLL_TAB;

use super::*;
use crate::testing::constants::{
    MANIPULATED_STEP, MANIPULATE_KEY, MANIPULATION_NUMBER, SIZED_STEPS, UNDO_KEY,
};
use crate::testing::{
    box_input, click_on, key_stroke, subwindow_marks, subwindow_rows, subwindow_tab_target,
    subwindow_tabs, UiDescriptionReader,
};

/// The keys this file presses, each by what it does here.
const LOAD_OVER_KEY: Key = Key::Character('o');

/// A text typed into the box of the dialog open and answered by ENTER, as a person answers it.
pub(super) fn type_and_answer(window: &mut UiWindow, text: &str) {
    let typed = box_input(&window.subwindow(), text).expect("a dialog with a box is open");
    window.perform(typed);
    window.perform(UiUserInput::Key(key_stroke(Key::Enter)));
}

/// A melodic pattern of the wizard's song that more than one clip plays, that has a note on the step the tests'
/// cursor goes to and more steps than that, and another of its kind.
pub(super) fn melodic_pattern(document: &Document) -> String {
    let setlist = document.setlist();
    let names = patterns_for_track(document.scope(), melodic_track(document));
    let is_long = |pattern: &Pattern| pattern.step_count() as usize > MANIPULATED_STEP + 1;
    let has_note = |pattern: &Pattern| note_steps(pattern).contains(&MANIPULATED_STEP);
    let found = names.into_iter().find(|name| {
        let pattern = setlist.pattern(name);
        pattern.is_some_and(|pattern| is_long(pattern) && has_note(pattern))
            && clips_playing(setlist, from_ref(name)) > 1
    });
    found.expect("the wizard's song has a long melodic pattern with a note there")
}

fn melodic_track(document: &Document) -> TrackId {
    let song = document.song();
    let mut melodic = song.shown_tracks().into_iter().filter(|track| !track.is_drum());
    melodic.next().map(|track| track.id()).unwrap_or_default()
}

/// The window on the wizard's song, a pattern's page open on it, the cursor on the tests' step.
pub(super) fn on_pattern(name: &str) -> UiWindow {
    let mut window = UiWindow::new(SetSession::new(wizard_song()));
    assert!(window.open(PageAddress::pattern(name)));
    window.session.navigation.trail_mut().top_mut().pattern.go_to_step(MANIPULATED_STEP);
    window
}

/// The most of the pattern's fields a walk down from its tab passes before its drawing.
const MOST_FIELDS_DOWN: usize = 8;

/// The pattern's page shown on a tab that draws it, the cursor put in the drawing by Down from the tab, through the
/// pattern's fields over the drawing, the drawing's own cursor where it was.
pub(super) fn down_into_drawing(window: &mut UiWindow, tab: TabName) {
    let visit = window.session.navigation.trail_mut().top_mut();
    visit.show_tab(Some(tab));
    visit.cursor = Some(Focus::Tab(tab));
    for _ in 0..MOST_FIELDS_DOWN {
        if window.session.navigation.trail().top().cursor == Some(Focus::GridCell) {
            return;
        }
        press(window, &[Key::Down]);
    }
}

pub(super) fn press(window: &mut UiWindow, keys: &[Key]) {
    for key in keys {
        window.perform(UiUserInput::Key(key_stroke(*key)));
    }
}

pub(super) fn set(window: &UiWindow) -> Setlist {
    window.session.document.setlist().clone()
}

/// The set as the model's operation, run by a session of its own on a copy of the window's set, leaves it.
pub(super) fn operated(
    window: &UiWindow,
    operation: &'static Operation,
    target: Target,
) -> Setlist {
    let mut expected = SetSession::new(Document::new(set(window), None));
    let _ = expected.run(operation, Request::new(target));
    expected.document.setlist().clone()
}

/// The open picker's row whose first cell is a text chosen as a person finds it: Right through the picker's tabs until
/// the tab shown lists it, Down until the cursor is on it, then ENTER; whether it was found.
pub(super) fn pick(window: &mut UiWindow, text: &str) -> bool {
    while let Some(subwindow) = picker_shown(window) {
        let rows = subwindow_rows(&subwindow);
        if rows.iter().any(|row| row == text) {
            go_to_row(window, text, rows.len());
            press(window, &[Key::Enter]);
            return true;
        }
        press(window, &[Key::Right]);
        if picker_shown(window) == Some(subwindow) {
            return false;
        }
    }
    false
}

/// The subwindow the open picker shows, where one is open.
fn picker_shown(window: &UiWindow) -> Option<UiSubwindowDescription> {
    window.session.picker().map(|_| window.subwindow())
}

/// To the top of the open picker of so many rows, then down it until its cursor is on the row whose first cell is a text.
fn go_to_row(window: &mut UiWindow, text: &str, rows: usize) {
    for _ in 0..rows {
        press(window, &[Key::Up]);
    }
    for _ in 0..rows {
        let cursor = picker_shown(window).and_then(|open| subwindow_marks(&open).0);
        if cursor.as_deref() == Some(text) {
            return;
        }
        press(window, &[Key::Down]);
    }
}

/// The answer the walk gives a manipulation's dialog: the tests' number, or the first other pattern.
fn answer_of(dialog: &Dialog) -> Option<Answer> {
    match dialog.input() {
        Some(DialogInput::TextInput(_)) => Some(Answer::Number(MANIPULATION_NUMBER)),
        Some(DialogInput::Choice(choice)) => choice.rows.first().map(|row| row.answer.clone()),
        None => Some(Answer::Yes),
        Some(DialogInput::Field { .. }) => None,
    }
}

/// Every manipulation of the session's list, chosen by M on a pattern's page and answered as asked, leaves the set as
/// the session's manipulation of the pattern does with the same answer and a generator in the same state, refusing what
/// it refuses in the info bar; each one made is one undo step.
#[test]
fn every_manipulation_from_the_window_leaves_the_set_as_the_sessions_manipulation_does() {
    let name = melodic_pattern(&wizard_song());
    let manipulations: Vec<&Manipulation> =
        Manipulation::tabs().into_iter().flat_map(|(_, manipulations)| manipulations).collect();
    assert_eq!(manipulations.len(), MANIPULATIONS.len(), "the list holds every manipulation once");
    let mut changed = 0;
    for manipulation in manipulations.iter().copied() {
        let label = manipulation.label;
        let mut expected = wizard_song();
        let target =
            WholePattern::new(expected.scope(), &name, MANIPULATED_STEP).expect("the pattern");
        let prompt = manipulation.prompt(expected.setlist(), &target);
        let answer = prompt.as_ref().ok().and_then(Option::as_ref).and_then(answer_of);
        let mut window = on_pattern(&name);
        let mut random = window.session.document.random().clone();
        let made = expected
            .change_whole_set(|scope, _| {
                manipulation.make(
                    scope,
                    ManipulationInput::new(&target, answer.as_ref()),
                    &mut random,
                )
            })
            .map_err(|refused| refused.lines.concat());
        let before = set(&window);
        press(&mut window, &[MANIPULATE_KEY]);
        assert!(pick(&mut window, label), "{label} is in Manipulate's list");
        match &answer {
            Some(Answer::Number(number)) => type_and_answer(&mut window, &number.to_string()),
            Some(Answer::Name(other)) => {
                assert!(pick(&mut window, other.as_str()), "{label} lists {other}");
            }
            _ => {}
        }
        assert_eq!(&set(&window), expected.setlist(), "{label}");
        match made {
            Ok(_) if set(&window) != before => {
                changed += 1;
                assert!(window.session.document.undo().is_some(), "{label} is an undo step");
                assert_eq!(set(&window), before, "{label} is one undo step");
            }
            Ok(_) => {}
            Err(refusal) => {
                assert!(window.session.status().is_refusal, "{label} is refused");
                assert_eq!(window.session.status().text, refusal, "{label}");
            }
        }
    }
    assert!(changed * 2 > manipulations.len(), "most manipulations change the pattern: {changed}");
}

/// M opens Manipulate in tabs in the order of the alphabet, the first shown; Right shows each in turn, listing its
/// manipulations in the order of the alphabet, whatever their letters' case, so that every manipulation is listed once.
#[test]
fn manipulate_shows_its_manipulations_in_tabs_each_in_the_order_of_the_alphabet() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    press(&mut window, &[MANIPULATE_KEY]);
    let opened = picker_shown(&window).expect("Manipulate is open");
    let (titles, _) = subwindow_tabs(&opened);
    let mut alphabetical = titles.clone();
    alphabetical.sort_by_key(|title| title.to_lowercase());
    assert_eq!(titles, alphabetical);
    let mut listed = 0;
    for title in &titles {
        let subwindow = picker_shown(&window).expect("Manipulate is open");
        assert_eq!(subwindow_tabs(&subwindow).1.as_ref(), Some(title));
        let rows = subwindow_rows(&subwindow);
        let mut sorted = rows.clone();
        sorted.sort_by_key(|row| row.to_lowercase());
        assert!(!rows.is_empty(), "{title} lists manipulations");
        assert_eq!(rows, sorted, "{title}");
        listed += rows.len();
        press(&mut window, &[Key::Right]);
    }
    assert_eq!(listed, MANIPULATIONS.len(), "every manipulation is listed once");
}

/// Tab shows a dialog's next tab, after the last the first, in Help (F1) and in Manipulate, a picker in tabs, the
/// dialog staying open over the pattern's page.
#[test]
fn tab_shows_a_dialogs_next_tab_and_after_the_last_the_first() {
    let name = melodic_pattern(&wizard_song());
    for opener in [Key::F1, MANIPULATE_KEY] {
        let mut window = on_pattern(&name);
        press(&mut window, &[opener]);
        let shown_tabs = |window: &mut UiWindow| {
            subwindow_tabs(&window.description().subwindow.expect("the dialog is open"))
        };
        let (titles, opened) = shown_tabs(&mut window);
        assert!(titles.len() > 1, "{opener:?} shows tabs");
        let at = titles.iter().position(|title| Some(title) == opened.as_ref());
        let at = at.expect("a tab is shown");
        for title in titles.iter().cycle().skip(at + 1).take(titles.len()) {
            press(&mut window, &[Key::Tab]);
            assert_eq!(shown_tabs(&mut window).1.as_ref(), Some(title), "{opener:?}");
        }
    }
}

/// A click on Manipulate's Roll tab shows it, and choosing roll left (at cursor) there rolls the steps up to the cursor
/// left, as the session's manipulation does: one undo step.
#[test]
fn a_manipulation_chosen_from_a_clicked_tab_is_made() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let before = set(&window);
    let manipulation =
        Manipulation::named(ManipulationLabel::ROLL_LEFT_AT_CURSOR).expect("the manipulation");
    let mut expected = wizard_song();
    let target = WholePattern::new(expected.scope(), &name, MANIPULATED_STEP).expect("the pattern");
    let mut random = window.session.document.random().clone();
    let made = expected.change_whole_set(|scope, _| {
        manipulation.make(scope, ManipulationInput::new(&target, None), &mut random)
    });
    assert!(made.is_ok(), "the manipulation is made");
    press(&mut window, &[MANIPULATE_KEY]);
    let opened = picker_shown(&window).expect("Manipulate is open");
    let roll = subwindow_tab_target(&opened, ManipulationTabLabel::ROLL).expect("a Roll tab");
    click_on(&mut window, roll, UiClickCount::Single);
    let shown = picker_shown(&window).expect("Manipulate is open");
    assert_eq!(subwindow_tabs(&shown).1.as_deref(), Some(ManipulationTabLabel::ROLL));
    assert!(pick(&mut window, manipulation.label), "the Roll tab lists {}", manipulation.label);
    assert_eq!(&set(&window), expected.setlist());
    assert_ne!(set(&window), before, "the pattern is rolled");
    assert!(window.session.document.undo().is_some());
    assert_eq!(set(&window), before, "one undo step");
}

/// Manipulate's clear all, clicked on its Clear tab over the Roll the pattern's page opens on, takes away every note of
/// the pattern at once, Manipulate closing, its length unchanged, as one undo step.
#[test]
fn manipulates_clear_all_clicked_on_the_roll_takes_away_every_note_and_leaves_the_length() {
    let name = melodic_pattern(&wizard_song());
    let mut reader = UiDescriptionReader::of(on_pattern(&name));
    let pattern = |reader: &UiDescriptionReader| {
        reader.window().session.document.setlist().pattern(&name).cloned().expect("the pattern")
    };
    let before = pattern(&reader);
    assert!(!note_steps(&before).is_empty(), "the pattern has notes");
    assert_eq!(reader.chosen_tab(), Some(MSG_WINDOW_ROLL_TAB), "the page opens on its Roll");
    reader.press(MANIPULATE_KEY);
    reader.click_subwindow_tab(ManipulationTabLabel::CLEAR);
    reader.click_subwindow_row(ManipulationLabel::CLEAR_ALL);
    assert!(!reader.is_subwindow_open(), "the click chooses the row, closing Manipulate");
    let after = pattern(&reader);
    assert!(note_steps(&after).is_empty(), "no note is left");
    assert_eq!(after.step_count(), before.step_count(), "the length is unchanged");
    reader.press(UNDO_KEY);
    assert_eq!(pattern(&reader), before, "one undo step brings the notes back");
}

/// ENTER on the field Steps sizes the pattern to the steps typed, asking first where steps that contain anything would
/// go; one undo step.
#[test]
fn enter_on_steps_sizes_a_pattern_asking_before_cutting_steps_that_contain_anything() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let before = set(&window);
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Field(FieldId::Size));
    press(&mut window, &[Key::Enter]);
    type_and_answer(&mut window, &SIZED_STEPS.to_string());
    if window.has_answer() {
        press(&mut window, &[Key::Enter]);
    }
    let steps =
        window.session.document.setlist().pattern(&name).map(|pattern| pattern.step_count());
    assert_eq!(steps, Some(SIZED_STEPS as i128));
    assert!(window.session.document.undo().is_some());
    assert_eq!(set(&window), before);
}

/// O lists the patterns of its kind, and loads the one chosen over the pattern, asking first where it has notes.
#[test]
fn o_loads_another_pattern_of_its_kind_over_the_pattern() {
    let document = wizard_song();
    let name = melodic_pattern(&document);
    let others = patterns_to_load_over(document.setlist(), &name);
    let other = others.first().cloned().expect("another pattern of its kind");
    let mut window = on_pattern(&name);
    let before = set(&window);
    press(&mut window, &[LOAD_OVER_KEY]);
    assert!(pick(&mut window, &other));
    if window.has_answer() {
        press(&mut window, &[Key::Enter]);
    }
    let setlist = window.session.document.setlist();
    assert_eq!(setlist.pattern_type(&name), setlist.pattern_type(&other));
    assert_eq!(
        setlist.pattern(&name).map(|held| held.step_count()),
        setlist.pattern(&other).map(|held| held.step_count())
    );
    assert!(window.session.document.undo().is_some());
    assert_eq!(set(&window), before);
}
