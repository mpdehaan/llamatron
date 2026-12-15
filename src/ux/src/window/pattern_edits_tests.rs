// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's whole-pattern edits by keys on the wizard's song: every munge, compared with the session's own, and
//! Size, Reconfigure and Load over, each read back from the set and undone as one step.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::munge_table::{
    Munge, MungeAnswer, MungeInput, MungeQuestion, MUNGES,
};
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::{DIRECTION, TIME_SIGNATURE};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_session::document::Document;
use llamatron_session::input::key::Key;
use llamatron_session::testing::fixtures;

use super::*;
use crate::testing::constants::{MUNGED_STEP, MUNGE_NUMBER, SIZED_STEPS, WIZARD_SEED};
use crate::testing::key_stroke;

/// The keys this file presses, each by what it does here.
const LOAD_OVER_KEY: Key = Key::Character('o');
const MUNGE_KEY: Key = Key::Character('m');
const RECONFIGURE_KEY: Key = Key::Character('r');
const SIZE_KEY: Key = Key::Character('s');

pub(super) fn wizard_song() -> Document {
    fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED)
}

/// A melodic pattern of the wizard's song that has more steps than the step the tests' cursor goes to, and another
/// of its kind.
pub(super) fn melodic_pattern(document: &Document) -> String {
    let setlist = document.setlist();
    let names = document.patterns_for_track(melodic_track(document));
    let long = names.into_iter().find(|name| {
        let pattern = setlist.pattern(name);
        pattern.is_some_and(|pattern| pattern.step_count() as usize > MUNGED_STEP + 1)
    });
    long.expect("the wizard's song has a long melodic pattern")
}

fn melodic_track(document: &Document) -> TrackId {
    let song = document.song();
    let mut melodic = song.shown_tracks().into_iter().filter(|track| !track.is_drum());
    melodic.next().map(|track| track.id()).unwrap_or_default()
}

/// The window on the wizard's song, a pattern's page open on it, the cursor on the tests' step.
pub(super) fn on_pattern(name: &str) -> UiWindow {
    let mut window = UiWindow::new(SetSession::new(wizard_song()));
    assert!(window.open(UiPageAddress::pattern(name)));
    window.trail.top_mut().pattern.go_to_step(MUNGED_STEP);
    window
}

pub(super) fn press(window: &mut UiWindow, keys: &[Key]) {
    for key in keys {
        window.perform(UiUserInput::Key(key_stroke(*key)));
    }
}

pub(super) fn set(window: &UiWindow) -> Setlist {
    window.session.document.setlist().clone()
}

/// Down the open picker until its cursor is on the row whose first cell is a text; whether it got there.
pub(super) fn pick(window: &mut UiWindow, text: &str) -> bool {
    let rows = |window: &UiWindow| match window.picker.as_ref().map(UiPicker::subwindow) {
        Some(UiSubwindowDescription::Open { look, .. }) => match *look {
            UiPageDescription::List(list) => {
                list.rows.iter().map(|row| row.name().to_string()).collect()
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    let names: Vec<String> = rows(window);
    let Some(at) = names.iter().position(|name| name == text) else {
        return false;
    };
    while window.picker.as_ref().is_some_and(|picker| picker.cursor < at) {
        press(window, &[Key::Down]);
    }
    press(window, &[Key::Enter]);
    true
}

/// Text typed into the open confirmation's box, then YES.
pub(super) fn type_and_answer(window: &mut UiWindow, text: &str) {
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow else {
        panic!("a box asks the number");
    };
    let target = text_box.target;
    window.perform(UiUserInput::Text(UiTextEntry { target, text: text.to_string() }));
    press(window, &[Key::Enter]);
}

/// The answer the walk gives a munge's question: the tests' number, or the first other pattern.
fn answer_of(question: &MungeQuestion) -> MungeAnswer {
    match question {
        MungeQuestion::Nothing => MungeAnswer::Nothing,
        MungeQuestion::Number(_) => MungeAnswer::Number(MUNGE_NUMBER),
        MungeQuestion::Pattern { names, .. } => {
            MungeAnswer::Pattern(names.first().cloned().unwrap_or_default())
        }
    }
}

/// Every munge of the session's list, chosen by M on a pattern's page and answered as asked, leaves the set as the
/// session's munge of the pattern does with the same answer and a generator in the same state, refusing what it refuses in the info
/// bar; each one made is one undo step.
#[test]
fn every_munge_from_the_window_leaves_the_set_as_the_sessions_munge_does() {
    let name = melodic_pattern(&wizard_song());
    let munges: Vec<&Munge> = Munge::groups().into_iter().flat_map(|(_, munges)| munges).collect();
    assert_eq!(munges.len(), MUNGES.len(), "the list holds every munge once");
    let mut changed = 0;
    for munge in munges.iter().copied() {
        let label = munge.label;
        let mut expected = wizard_song();
        let target = WholePattern::new(expected.scope(), &name, MUNGED_STEP).expect("the pattern");
        let question = munge.question(expected.setlist(), &target);
        let answer = question.as_ref().map(answer_of).unwrap_or(MungeAnswer::Nothing);
        let mut window = on_pattern(&name);
        let mut random = window.session.random.clone();
        let made = expected
            .change_set_in(|scope| {
                munge.make(scope, MungeInput::new(&target, &answer, &mut random))
            })
            .map_err(|refused| refused.lines.concat());
        let before = set(&window);
        press(&mut window, &[MUNGE_KEY]);
        assert!(pick(&mut window, label), "{label} is in Munge's list");
        match (&question, &answer) {
            (Ok(MungeQuestion::Number(_)), _) => {
                type_and_answer(&mut window, &MUNGE_NUMBER.to_string());
            }
            (Ok(MungeQuestion::Pattern { .. }), MungeAnswer::Pattern(other)) => {
                assert!(pick(&mut window, other), "{label} lists {other}");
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
                assert!(window.notice.is_refusal, "{label} is refused");
                assert_eq!(window.notice.text, refusal, "{label}");
            }
        }
    }
    assert!(changed * 2 > munges.len(), "most munges change the pattern: {changed}");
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

/// R lists what Reconfigure changes; its Direction sets the way the pattern plays its steps.
#[test]
fn r_reconfigures_the_direction_a_pattern_plays_its_steps() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let before = set(&window);
    let direction = StepDirection::ALL[StepDirection::ALL.len() - 1];
    press(&mut window, &[RECONFIGURE_KEY]);
    let label = llamatron_session::document::whole_pattern::Reconfiguration::Direction.label();
    assert!(pick(&mut window, label));
    assert!(pick(&mut window, &llamatron_strings::spoken::as_words(direction.word())));
    let set_to =
        window.session.document.setlist().pattern(&name).map(|pattern| pattern.get(&DIRECTION));
    assert_eq!(set_to, Some(direction));
    assert!(window.session.document.undo().is_some());
    assert_eq!(set(&window), before);
}

/// Reconfigure's Time signature stores a time signature typed, as the pattern's field stores it, and refuses another
/// text in the setting's own words, the text in parentheses, nothing changed.
#[test]
fn r_types_a_time_signature_refusing_a_text_that_is_none() {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let (typed, not_one) = ("6/8", "7/9");
    let label = llamatron_session::document::whole_pattern::Reconfiguration::TimeSignature.label();
    press(&mut window, &[RECONFIGURE_KEY]);
    assert!(pick(&mut window, label));
    type_and_answer(&mut window, typed);
    let signature = |window: &UiWindow| {
        let pattern = window.session.document.setlist().pattern(&name).cloned();
        pattern.and_then(|pattern| pattern.own(&TIME_SIGNATURE)).map(|own| own.to_text())
    };
    assert_eq!(signature(&window).as_deref(), Some(typed));
    let stored = set(&window);
    press(&mut window, &[RECONFIGURE_KEY]);
    assert!(pick(&mut window, label));
    type_and_answer(&mut window, not_one);
    assert_eq!(set(&window), stored, "nothing changes");
    let refusal = window.status();
    assert!(refusal.is_refusal);
    assert!(refusal.text.contains(&format!("({not_one})")), "{}", refusal.text);
}

/// O lists the patterns of its kind, and loads the one chosen over the pattern, asking first where it has notes.
#[test]
fn o_loads_another_pattern_of_its_kind_over_the_pattern() {
    let document = wizard_song();
    let name = melodic_pattern(&document);
    let others = document.patterns_to_load_over(&name);
    let other = others.first().cloned().expect("another pattern of its kind");
    let mut window = on_pattern(&name);
    let before = set(&window);
    press(&mut window, &[LOAD_OVER_KEY]);
    assert!(pick(&mut window, &other));
    if window.has_answer() {
        press(&mut window, &[Key::Enter]);
    }
    let setlist = window.session.document.setlist();
    let kind = |pattern: &str| setlist.pattern(pattern).map(|found| found.get(&TRACK_TYPE));
    assert_eq!(kind(&name), kind(&other));
    assert_eq!(
        setlist.pattern(&name).map(|held| held.step_count()),
        setlist.pattern(&other).map(|held| held.step_count())
    );
    assert!(window.session.document.undo().is_some());
    assert_eq!(set(&window), before);
}
