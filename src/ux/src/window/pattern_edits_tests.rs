// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's whole-pattern edits by keys on the wizard's song: every munge, compared with the session's own, and
//! Size and Load over, each read back from the set and undone as one step.

use std::slice::from_ref;

use llamatron_document::testing::fixtures;
use llamatron_document::Document;
use llamatron_model::commands::dialog::{Answer, Dialog, DialogInput};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::munge_table::{Munge, MungeInput, MUNGES};
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::whole_pattern::{patterns_to_load_over, WholePattern};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::uses::clips_playing;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{MungeLabel, MungeTabLabel};
use llamatron_strings::text::window::MSG_WINDOW_ROLL_TAB;

use super::*;
use crate::testing::constants::{
    MUNGED_STEP, MUNGE_KEY, MUNGE_NUMBER, SIZED_STEPS, UNDO_KEY, WIZARD_SEED,
};
use crate::testing::{
    click_on, key_stroke, subwindow_marks, subwindow_rows, subwindow_tab_target, subwindow_tabs,
    UiDescriptionReader,
};
use crate::window::tests::type_and_answer;

/// The keys this file presses, each by what it does here.
const LOAD_OVER_KEY: Key = Key::Character('o');
const SIZE_KEY: Key = Key::Character('s');

pub(super) fn wizard_song() -> Document {
    fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED)
}

/// A melodic pattern of the wizard's song that more than one clip plays, that has a note on the step the tests'
/// cursor goes to and more steps than that, and another of its kind.
pub(super) fn melodic_pattern(document: &Document) -> String {
    let setlist = document.setlist();
    let names = patterns_for_track(document.scope(), melodic_track(document));
    let is_long = |pattern: &Pattern| pattern.step_count() as usize > MUNGED_STEP + 1;
    let has_note = |pattern: &Pattern| note_steps(pattern).contains(&MUNGED_STEP);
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
    window.session.navigation.trail_mut().top_mut().pattern.go_to_step(MUNGED_STEP);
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

/// The answer the walk gives a munge's dialog: the tests' number, or the first other pattern.
fn answer_of(dialog: &Dialog) -> Option<Answer> {
    match dialog.input() {
        Some(DialogInput::TextInput(_)) => Some(Answer::Number(MUNGE_NUMBER)),
        Some(DialogInput::Choice(choice)) => choice.rows.first().map(|row| row.answer.clone()),
        None => Some(Answer::Yes),
        Some(DialogInput::Field { .. }) => None,
    }
}

/// Every munge of the session's list, chosen by M on a pattern's page and answered as asked, leaves the set as the
/// session's munge of the pattern does with the same answer and a generator in the same state, refusing what it refuses in the info
/// bar; each one made is one undo step.
#[test]
fn every_munge_from_the_window_leaves_the_set_as_the_sessions_munge_does() {
    let name = melodic_pattern(&wizard_song());
    let munges: Vec<&Munge> = Munge::tabs().into_iter().flat_map(|(_, munges)| munges).collect();
    assert_eq!(munges.len(), MUNGES.len(), "the list holds every munge once");
    let mut changed = 0;
    for munge in munges.iter().copied() {
        let label = munge.label;
        let mut expected = wizard_song();
        let target = WholePattern::new(expected.scope(), &name, MUNGED_STEP).expect("the pattern");
        let prompt = munge.prompt(expected.setlist(), &target);
        let answer = prompt.as_ref().ok().and_then(Option::as_ref).and_then(answer_of);
        let mut window = on_pattern(&name);
        let mut random = window.session.document.random().clone();
        let made = expected
            .change_whole_set(|scope, _| {
                munge.make(scope, MungeInput::new(&target, answer.as_ref()), &mut random)
            })
            .map_err(|refused| refused.lines.concat());
        let before = set(&window);
        press(&mut window, &[MUNGE_KEY]);
        assert!(pick(&mut window, label), "{label} is in Munge's list");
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
    assert!(changed * 2 > munges.len(), "most munges change the pattern: {changed}");
}

/// M opens Munge in tabs in the order of the alphabet, the first shown; Right shows each in turn, listing its munges
/// in the order of the alphabet, whatever their letters' case, so that every munge is listed once.
#[test]
fn munge_shows_its_munges_in_tabs_each_in_the_order_of_the_alphabet() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    press(&mut window, &[MUNGE_KEY]);
    let opened = picker_shown(&window).expect("Munge is open");
    let (titles, _) = subwindow_tabs(&opened);
    let mut alphabetical = titles.clone();
    alphabetical.sort_by_key(|title| title.to_lowercase());
    assert_eq!(titles, alphabetical);
    let mut listed = 0;
    for title in &titles {
        let subwindow = picker_shown(&window).expect("Munge is open");
        assert_eq!(subwindow_tabs(&subwindow).1.as_ref(), Some(title));
        let rows = subwindow_rows(&subwindow);
        let mut sorted = rows.clone();
        sorted.sort_by_key(|row| row.to_lowercase());
        assert!(!rows.is_empty(), "{title} lists munges");
        assert_eq!(rows, sorted, "{title}");
        listed += rows.len();
        press(&mut window, &[Key::Right]);
    }
    assert_eq!(listed, MUNGES.len(), "every munge is listed once");
}

/// Tab shows a dialog's next tab, after the last the first, in Help (F1) and in Munge, a picker in tabs, the dialog
/// staying open over the pattern's page.
#[test]
fn tab_shows_a_dialogs_next_tab_and_after_the_last_the_first() {
    let name = melodic_pattern(&wizard_song());
    for opener in [Key::F1, MUNGE_KEY] {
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

/// A click on Munge's Roll tab shows it, and choosing roll left (at cursor) there rolls the steps up to the cursor
/// left, as the session's munge does: one undo step.
#[test]
fn a_munge_chosen_from_a_clicked_tab_is_made() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let before = set(&window);
    let munge = Munge::named(MungeLabel::ROLL_LEFT_AT_CURSOR).expect("the munge");
    let mut expected = wizard_song();
    let target = WholePattern::new(expected.scope(), &name, MUNGED_STEP).expect("the pattern");
    let mut random = window.session.document.random().clone();
    let made = expected.change_whole_set(|scope, _| {
        munge.make(scope, MungeInput::new(&target, None), &mut random)
    });
    assert!(made.is_ok(), "the munge is made");
    press(&mut window, &[MUNGE_KEY]);
    let opened = picker_shown(&window).expect("Munge is open");
    let roll = subwindow_tab_target(&opened, MungeTabLabel::ROLL).expect("a Roll tab");
    click_on(&mut window, roll, UiClickCount::Single);
    let shown = picker_shown(&window).expect("Munge is open");
    assert_eq!(subwindow_tabs(&shown).1.as_deref(), Some(MungeTabLabel::ROLL));
    assert!(pick(&mut window, munge.label), "the Roll tab lists {}", munge.label);
    assert_eq!(&set(&window), expected.setlist());
    assert_ne!(set(&window), before, "the pattern is rolled");
    assert!(window.session.document.undo().is_some());
    assert_eq!(set(&window), before, "one undo step");
}

/// Munge's clear all, clicked on its Clear tab over the Roll the pattern's page opens on, takes away every note of the
/// pattern at once, Munge closing, its length unchanged, as one undo step.
#[test]
fn munges_clear_all_clicked_on_the_roll_takes_away_every_note_and_keeps_the_length() {
    let name = melodic_pattern(&wizard_song());
    let mut reader = UiDescriptionReader::of(on_pattern(&name));
    let pattern = |reader: &UiDescriptionReader| {
        reader.window().session.document.setlist().pattern(&name).cloned().expect("the pattern")
    };
    let before = pattern(&reader);
    assert!(!note_steps(&before).is_empty(), "the pattern has notes");
    assert_eq!(reader.chosen_tab(), Some(MSG_WINDOW_ROLL_TAB), "the page opens on its Roll");
    reader.press(MUNGE_KEY);
    assert!(reader.click_subwindow_tab(MungeTabLabel::CLEAR), "Munge has a Clear tab");
    assert!(reader.click_subwindow_row(MungeLabel::CLEAR_ALL), "{:?}", reader.subwindow_rows());
    assert!(!reader.is_subwindow_open(), "the click chooses the row, closing Munge");
    let after = pattern(&reader);
    assert!(note_steps(&after).is_empty(), "no note is left");
    assert_eq!(after.step_count(), before.step_count(), "the length is unchanged");
    reader.press(UNDO_KEY);
    assert_eq!(pattern(&reader), before, "one undo step brings the notes back");
}

/// S sizes the pattern to the steps typed, asking first where steps that hold anything would go; one undo step.
#[test]
fn s_sizes_a_pattern_asking_before_cutting_steps_that_hold_anything() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let before = set(&window);
    press(&mut window, &[SIZE_KEY]);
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
