// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's whole-pattern edits by keys on the wizard's song: every manipulation, compared with the
//! session's own, and Steps and Load over, each read back from the page or the set and undone as one step.

use std::slice::from_ref;

use llamatron_document::testing::fixtures::{with_fixed_random, wizard_song};
use llamatron_document::Document;
use llamatron_drawing::drawn::Role;
use llamatron_model::commands::dialog::{Answer, Dialog, DialogInput};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::manipulation_table::{
    Manipulation, ManipulationInput, MANIPULATIONS,
};
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::whole_pattern::{patterns_to_load_over, WholePattern};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::uses::clips_playing;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{ManipulationLabel, ManipulationTabLabel, MSG_STEPS_SHORT_LABEL};

use crate::testing::constants::{
    MANIPULATED_STEP, MANIPULATE_KEY, MANIPULATION_NUMBER, SIZED_STEPS, UNDO_KEY,
};
use crate::testing::{subwindow_tabs, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The keys this file presses, each by what it does here.
const LOAD_OVER_KEY: Key = Key::Character('o');

/// A text typed into the box of the dialog open and answered by ENTER, as a person answers it.
pub(super) fn type_and_answer(reader: &mut UiDescriptionReader, text: &str) {
    reader.type_in_box(text);
    reader.press(Key::Enter);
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

/// The page of a pattern of the wizard's song opened from the sidebar, the cursor in its drawing on the tests' step.
/// What plays is on a clock that stays where it is.
pub(super) fn on_pattern(name: &str) -> UiDescriptionReader {
    on_pattern_on_clock(name, &TestClock::default())
}

/// The same page, what plays on a clock that the test moves on by hand.
pub(super) fn on_pattern_on_clock(name: &str, clock: &TestClock) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::from_document_on_clock(wizard_song(), clock);
    reader.open_pattern(name);
    reader.move_to_step(MANIPULATED_STEP + 1);
    reader
}

/// The row of the open picker with some words chosen by ENTER, on the first of its tabs that lists it.
fn choose_listed(reader: &mut UiDescriptionReader, words: &str) {
    let is_listed =
        |reader: &UiDescriptionReader| reader.subwindow_rows().iter().any(|row| row == words);
    for title in shown_tabs(reader).0 {
        if is_listed(reader) {
            break;
        }
        reader.click_subwindow_tab(&title);
    }
    reader.move_to_subwindow_row(words);
    reader.press(Key::Enter);
}

/// The titles of the open dialog's tabs, and the one shown.
#[track_caller]
fn shown_tabs(reader: &UiDescriptionReader) -> (Vec<String>, Option<String>) {
    subwindow_tabs(reader.subwindow().expect("a dialog is open"))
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

/// A set as the model's manipulation of a pattern leaves it, or why it refuses, with the answer given to its dialog.
struct UiManipulated {
    document: Document,
    answer: Option<Answer>,
    refusal: Option<String>,
}

/// The wizard's song as the model's manipulation of a pattern leaves it, what it draws at random being what the window
/// draws.
fn manipulated(name: &str, manipulation: &Manipulation) -> UiManipulated {
    let mut document = with_fixed_random(wizard_song());
    let target = WholePattern::new(document.scope(), name, MANIPULATED_STEP).expect("the pattern");
    let prompt = manipulation.prompt(document.setlist(), &target);
    let answer = prompt.as_ref().ok().and_then(Option::as_ref).and_then(answer_of);
    let mut random = document.random().clone();
    let input = ManipulationInput::new(&target, answer.as_ref());
    let made = document.change_whole_set(|scope, _| manipulation.make(scope, input, &mut random));
    let refusal = made.err().map(|refused| refused.lines.concat());
    UiManipulated { document, answer, refusal }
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
        let UiManipulated { document: expected, answer, refusal } =
            manipulated(&name, manipulation);
        let mut reader = on_pattern(&name);
        let before = reader.saved_set();
        reader.press(MANIPULATE_KEY);
        choose_listed(&mut reader, label);
        match &answer {
            Some(Answer::Number(number)) => type_and_answer(&mut reader, &number.to_string()),
            Some(Answer::Name(other)) => choose_listed(&mut reader, other),
            _ => {}
        }
        let after = reader.saved_set();
        assert_eq!(after, expected.file_text(), "{label}");
        if let Some(refusal) = refusal {
            let status = reader.status().expect("a message");
            assert!(status.is_refusal, "{label} is refused");
            assert_eq!(status.text, refusal, "{label}");
        } else if after != before {
            changed += 1;
            if reader.is_subwindow_open() {
                // A manipulation that makes patterns lists them in a message.
                reader.press(Key::Escape);
            }
            reader.press(UNDO_KEY);
            assert_eq!(reader.saved_set(), before, "{label} is one undo step");
        }
    }
    assert!(changed * 2 > manipulations.len(), "most manipulations change the pattern: {changed}");
}

/// M opens Manipulate in tabs in the order of the alphabet, the first shown; Right shows each in turn, listing its
/// manipulations in the order of the alphabet, whatever their letters' case, so that every manipulation is listed once.
#[test]
fn manipulate_shows_its_manipulations_in_tabs_each_in_the_order_of_the_alphabet() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    reader.press(MANIPULATE_KEY);
    let (titles, opened) = shown_tabs(&reader);
    let mut alphabetical = titles.clone();
    alphabetical.sort_by_key(|title| title.to_lowercase());
    assert_eq!(titles, alphabetical);
    assert_eq!(opened.as_ref(), titles.first());
    let mut listed = Vec::new();
    for title in &titles {
        reader.click_subwindow_tab(title);
        let rows = reader.subwindow_rows();
        let mut sorted = rows.clone();
        sorted.sort_by_key(|row| row.to_lowercase());
        assert!(!rows.is_empty(), "{title} lists manipulations");
        assert_eq!(rows, sorted, "{title}");
        listed.push(rows);
    }
    let count: usize = listed.iter().map(Vec::len).sum();
    assert_eq!(count, MANIPULATIONS.len(), "every manipulation is listed once");
    reader.click_subwindow_tab(&titles[0]);
    for (title, rows) in titles.iter().zip(&listed).skip(1) {
        reader.arrow_to(Key::Right, rows[0].as_str());
        assert_eq!(shown_tabs(&reader).1.as_ref(), Some(title));
    }
}

/// Tab shows a dialog's next tab, after the last the first, in Help (F1) and in Manipulate, a picker in tabs, the
/// dialog staying open over the pattern's page.
#[test]
fn tab_shows_a_dialogs_next_tab_and_after_the_last_the_first() {
    let name = melodic_pattern(&wizard_song());
    for opener in [Key::F1, MANIPULATE_KEY] {
        let mut reader = on_pattern(&name);
        reader.press(opener);
        let (titles, opened) = shown_tabs(&reader);
        assert!(titles.len() > 1, "{opener:?} shows tabs");
        let at = titles.iter().position(|title| Some(title) == opened.as_ref());
        let at = at.expect("a tab is shown");
        for title in titles.iter().cycle().skip(at + 1).take(titles.len()) {
            reader.press(Key::Tab);
            assert_eq!(shown_tabs(&reader).1.as_ref(), Some(title), "{opener:?}");
        }
    }
}

/// A click on Manipulate's Roll tab shows it, and choosing roll left (at cursor) there rolls the steps up to the cursor
/// left, as the session's manipulation does: one undo step.
#[test]
fn a_manipulation_chosen_from_a_clicked_tab_is_made() {
    let name = melodic_pattern(&wizard_song());
    let label = ManipulationLabel::ROLL_LEFT_AT_CURSOR;
    let manipulation = Manipulation::named(label).expect("the manipulation");
    let expected = manipulated(&name, manipulation);
    assert_eq!(expected.refusal, None, "the manipulation is made");
    let mut reader = on_pattern(&name);
    let before = reader.saved_set();
    reader.press(MANIPULATE_KEY);
    reader.click_subwindow_tab(ManipulationTabLabel::ROLL);
    assert_eq!(shown_tabs(&reader).1.as_deref(), Some(ManipulationTabLabel::ROLL));
    reader.move_to_subwindow_row(label);
    reader.press(Key::Enter);
    assert_eq!(reader.saved_set(), expected.document.file_text());
    assert_ne!(reader.saved_set(), before, "the pattern is rolled");
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before, "one undo step");
}

/// Manipulate's clear all, clicked on its Clear tab over the Roll the pattern's page opens on, takes away every note of
/// the pattern at once, Manipulate closing, its length unchanged, as one undo step.
#[test]
fn manipulates_clear_all_clicked_on_the_roll_takes_away_every_note_and_leaves_the_length() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    let shown = |reader: &UiDescriptionReader| {
        let notes = reader.pattern_grid().notes(Role::Note);
        (notes, reader.value(MSG_STEPS_SHORT_LABEL).to_string())
    };
    let (notes, steps) = shown(&reader);
    assert!(!notes.is_empty(), "the pattern has notes");
    let before = reader.saved_set();
    reader.press(MANIPULATE_KEY);
    reader.click_subwindow_tab(ManipulationTabLabel::CLEAR);
    reader.click_subwindow_row(ManipulationLabel::CLEAR_ALL);
    assert!(!reader.is_subwindow_open(), "the click chooses the row, closing Manipulate");
    let (left, steps_left) = shown(&reader);
    assert!(left.is_empty(), "no note is left");
    assert_eq!(steps_left, steps, "the length is unchanged");
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before, "one undo step brings the notes back");
}

/// ENTER on the field Steps sizes the pattern to the steps typed, asking first where steps that contain anything would
/// go; one undo step.
#[test]
fn enter_on_steps_sizes_a_pattern_asking_before_cutting_steps_that_contain_anything() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    let before = reader.saved_set();
    reader.click(MSG_STEPS_SHORT_LABEL, UiClickCount::Single);
    reader.press(Key::Enter);
    type_and_answer(&mut reader, &SIZED_STEPS.to_string());
    assert!(reader.is_subwindow_open(), "steps with notes are cut only once it is confirmed");
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_STEPS_SHORT_LABEL), SIZED_STEPS.to_string());
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before);
}

/// O opens the window of the patterns with those of its kind, and loads the one chosen over the pattern, asking first
/// where it has notes.
#[test]
fn o_loads_another_pattern_of_its_kind_over_the_pattern() {
    let document = wizard_song();
    let name = melodic_pattern(&document);
    let others = patterns_to_load_over(document.setlist(), &name);
    let mut reader = on_pattern(&name);
    let before = reader.saved_set();
    reader.press(LOAD_OVER_KEY);
    assert_eq!(reader.tiles(), others, "the patterns of its kind");
    reader.take_tile(&others[0]);
    assert!(reader.is_subwindow_open(), "a pattern with notes is loaded over once it is confirmed");
    assert!(reader.tiles().is_empty(), "the question is over the page");
    reader.press(Key::Escape);
    assert_eq!(reader.tiles(), others, "ESC goes back to the choice");
    assert_eq!(reader.saved_set(), before, "nothing is loaded");
    reader.press(Key::Enter);
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "loaded");
    let shown = |reader: &UiDescriptionReader| {
        let notes = reader.pattern_grid().notes(Role::Note);
        (notes, reader.value(MSG_STEPS_SHORT_LABEL).to_string())
    };
    let loaded = shown(&reader);
    reader.press(UNDO_KEY);
    assert_eq!(reader.saved_set(), before);
    reader.open_pattern(&others[0]);
    assert_eq!(shown(&reader), loaded, "its notes and its steps are the other's");
}
