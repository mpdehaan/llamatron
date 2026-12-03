// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the File/Global page.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_names::file_format::VISUALIZER_NAMES;
use llamatron_names::test_names;

use super::*;
use crate::document::settings::{hidden_visualizers, mode_name};
use crate::document::Document;
use crate::fields::field_page::FieldPage;
use crate::keybindings::{
    ConfirmDialog as ConfirmKeys, FieldPage as FieldKeys, PickManyDialog as PickKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::screen_reader::{go_right_to, go_to, press, Screen};
use crate::testing::sets::set_path;

fn new_set() -> App {
    App::new(Document::new_set().expect("a new set"))
}

#[test]
fn default_octave_steps_to_the_highest_octave_and_stops() {
    let mut tracker = Tracker::new(new_set().document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_DEFAULT_OCTAVE_LABEL;
    go_to(&mut tracker, &[label]);
    go_right_to(&mut tracker, label);
    assert!(!Screen::of(&tracker).has_key(&FieldKeys::ENTER));
    for _ in MIN_OCTAVE..=MAX_OCTAVE {
        press(&mut tracker, &FieldKeys::MORE);
    }
    let setlist = tracker.app.document.setlist();
    let written = setlist.stored_value(SetlistSetting::DEFAULT_OCTAVE);
    assert_eq!(written.and_then(Data::as_i64), Some(MAX_OCTAVE));
}

#[test]
fn hide_visualizers_picks_modes_together_and_none_leaves_the_setting_out() {
    let mut tracker = Tracker::new(new_set().document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_HIDE_VISUALIZERS_LABEL;
    let hidden_mode = VISUALIZER_NAMES[1];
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
    let hidden = hidden_visualizers(tracker.app.document.setlist());
    assert_eq!(hidden, vec![hidden_mode.to_string()]);
    assert!(Screen::of(&tracker)
        .value_at_cursor(label)
        .is_some_and(|shown| shown.starts_with(&shown_mode)));
    flip_the_mode(&mut tracker);
    let setlist = tracker.app.document.setlist();
    assert!(setlist
        .stored_value(SetlistSetting::HIDDEN_VISUALIZERS)
        .is_none());
}

#[test]
fn new_asks_about_unsaved_changes_then_starts_a_new_set() {
    let path = set_path("pages/clip_of_two_patterns.yml");
    let mut document = Document::open(&path).expect("the scenario's set opens");
    document.change_set(|setlist| {
        setlist.set_written(SetlistSetting::TITLE, Some(Data::text(test_names::CHANGED)));
    });
    let mut tracker = Tracker::new(document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    go_to(&mut tracker, &[labels::MSG_NEW_SET_BUTTON]);
    press(&mut tracker, &FieldKeys::ENTER);
    let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
    assert!(title.contains(messages::MSG_UNSAVED_TITLE), "{title}");
    assert_eq!(
        tracker.app.document.path(),
        Some(path.as_path()),
        "nothing changes before the answer"
    );
    press(&mut tracker, &ConfirmKeys::ANSWER);
    assert_eq!(tracker.app.document.path(), None);
    assert_eq!(Screen::of(&tracker).status(), messages::MSG_STARTED_NEW);
}
