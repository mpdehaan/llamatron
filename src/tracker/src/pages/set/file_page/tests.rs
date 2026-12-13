// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the File/Global page.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::file::constants::file_format::STEP_SIZE_CHOICES;
use llamatron_model::objects::choices::visualizer::Visualizer;
use llamatron_model::objects::setlist;
use llamatron_model::objects::setlist::DEFAULT_STEP_SIZE;
use llamatron_model::values::note::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_screen_reader::reader::{go_right_to, go_to, press, Screen};
use llamatron_session::document::settings::mode_name;
use llamatron_session::document::Document;
use llamatron_session::testing::fixtures::empty_set;

use super::*;
use crate::fields::field_page::FieldPage;
use crate::keybindings::{
    ConfirmDialog as ConfirmKeys, FieldPage as FieldKeys, PickManyDialog as PickKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::sets::set_path;
use crate::testing::test_names;

fn new_set() -> App {
    App::new(empty_set())
}

#[test]
fn default_octave_steps_to_the_highest_octave_and_stops() {
    let mut tracker = Tracker::new(new_set().session.document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_DEFAULT_OCTAVE_LABEL;
    go_to(&mut tracker, &[label]);
    go_right_to(&mut tracker, label);
    assert!(!Screen::of(&tracker).has_key(&FieldKeys::ENTER));
    for _ in MIN_OCTAVE..=MAX_OCTAVE {
        press(&mut tracker, &FieldKeys::MORE);
    }
    let setlist = tracker.app.session.document.setlist();
    assert_eq!(setlist.own(&setlist::DEFAULT_OCTAVE), Some(MAX_OCTAVE));
}

#[test]
fn step_size_shows_its_default_and_steps_to_the_next_size() {
    let mut tracker = Tracker::new(new_set().session.document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_STEP_SIZE_LABEL;
    go_to(&mut tracker, &[label]);
    go_right_to(&mut tracker, label);
    let shown = Screen::of(&tracker).value_at_cursor(label).unwrap_or_default();
    assert!(shown.starts_with(DEFAULT_STEP_SIZE), "{shown}");
    press(&mut tracker, &FieldKeys::MORE);
    let place =
        STEP_SIZE_CHOICES.iter().position(|size| *size == DEFAULT_STEP_SIZE).unwrap_or_default();
    let next = STEP_SIZE_CHOICES[place + 1].to_string();
    let own = tracker.app.session.document.setlist().own(&setlist::STEP_SIZE);
    assert_eq!(own.map(|size| size.to_string()), Some(next));
}

#[test]
fn hide_visualizers_picks_modes_together_and_none_leaves_the_setting_out() {
    let mut tracker = Tracker::new(new_set().session.document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_HIDE_VISUALIZERS_LABEL;
    let hidden_mode = Visualizer::WORDS[1];
    let shown_mode = mode_name(hidden_mode);
    let flip_the_mode = |tracker: &mut Tracker| {
        go_to(tracker, &[label]);
        press(tracker, &FieldKeys::ENTER);
        assert_eq!(Screen::of(tracker).dialog_title().as_deref(), Some(label));
        go_to(tracker, &[&shown_mode]);
        press(tracker, &PickKeys::FLIP);
        press(tracker, &PickKeys::DONE);
    };
    flip_the_mode(&mut tracker);
    let hidden = tracker.app.session.document.setlist().own(&setlist::HIDDEN_VISUALIZERS);
    assert_eq!(hidden, Some(vec![hidden_mode.to_string()]));
    assert!(Screen::of(&tracker)
        .value_at_cursor(label)
        .is_some_and(|shown| shown.starts_with(&shown_mode)));
    flip_the_mode(&mut tracker);
    let setlist = tracker.app.session.document.setlist();
    assert!(setlist.own(&setlist::HIDDEN_VISUALIZERS).is_none());
}

#[test]
fn new_asks_about_unsaved_changes_then_starts_a_new_set() {
    let path = set_path("pages/clip_of_two_patterns.yml");
    let mut document = Document::open(&path).expect("the scenario's set opens");
    document.change_set(|setlist| {
        setlist.set(&setlist::TITLE, Some(test_names::CHANGED.to_string())).expect("a title");
    });
    let mut tracker = Tracker::new(document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    go_to(&mut tracker, &[labels::MSG_NEW_SET_BUTTON]);
    press(&mut tracker, &FieldKeys::ENTER);
    let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
    assert!(title.contains(messages::MSG_UNSAVED_TITLE), "{title}");
    assert_eq!(
        tracker.app.session.document.path(),
        Some(path.as_path()),
        "nothing changes before the answer"
    );
    press(&mut tracker, &ConfirmKeys::ANSWER);
    assert_eq!(tracker.app.session.document.path(), None);
    assert_eq!(Screen::of(&tracker).status(), messages::MSG_STARTED_NEW);
}
