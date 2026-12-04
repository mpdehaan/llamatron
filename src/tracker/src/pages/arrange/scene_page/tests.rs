// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the scene page.

use llamatron_names::{label_keys, test_names};
use llamatron_strings::shown::percent;
use llamatron_strings::{legends, marks};

use super::*;
use crate::fields::field_page::FieldPage;
use crate::fields::pickers::AS_WRITTEN;
use crate::keybindings::{
    ArrangePage as ArrangeKeys, FieldPage as FieldKeys, Page as PageKeys,
    PromptDialog as PromptKeys, ValueField as ValueKeys,
};
use crate::main::tracker::Tracker;
use crate::page_core::app::{LARGE_HEIGHT, LARGE_WIDTH};
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{go_down_to, go_to, press, turn_to_tab, Screen};

fn type_name(tracker: &mut Tracker, old: &str, new: &str) {
    for _ in old.chars() {
        press(tracker, &PromptKeys::ERASE);
    }
    for character in new.chars() {
        tracker.press(&character.to_string());
    }
    press(tracker, &PromptKeys::DONE);
}

fn scene_names(tracker: &Tracker) -> Vec<Option<String>> {
    tracker
        .app
        .document
        .song()
        .scenes()
        .iter()
        .map(Scene::name)
        .collect()
}

#[test]
fn a_scene_with_no_tempo_of_its_own_shows_the_songs_as_a_percent_as_entry_does() {
    let mut tracker = Scenario::TWO_SCENES.on_scene(file_format::SectionKind::INTRO);
    go_to(&mut tracker, &[labels::MSG_TEMPO_LABEL]);
    let shown = Screen::of(&tracker)
        .value_at_cursor(labels::MSG_TEMPO_LABEL)
        .unwrap_or_default();
    assert!(shown.starts_with(&percent(AS_WRITTEN)), "{shown}");
    assert!(!shown.ends_with(marks::MSG_FROM_SONG_SHOWN), "{shown}");
}

#[test]
fn the_legend_reads_enter_on_the_name_as_rename() {
    let mut tracker = Scenario::TWO_SCENES.on_scene(file_format::SectionKind::INTRO);
    go_to(&mut tracker, &[labels::MSG_NAME_LABEL]);
    let screen = Screen::of(&tracker);
    assert!(
        screen.has_key_labeled(&FieldKeys::ENTER, legends::What::RENAME),
        "{:#?}",
        screen.legend()
    );
}

#[test]
fn enter_on_the_name_renames_the_scene_and_refuses_a_taken_name() {
    let mut tracker = Scenario::TWO_SCENES.on_scene(file_format::SectionKind::INTRO);
    let name = [labels::MSG_NAME_LABEL];
    go_to(&mut tracker, &name);
    press(&mut tracker, &FieldKeys::ENTER);
    type_name(
        &mut tracker,
        file_format::SectionKind::INTRO,
        test_names::DAWN,
    );
    assert_eq!(
        scene_names(&tracker),
        vec![
            Some(test_names::DAWN.to_string()),
            Some(file_format::SectionKind::VERSE.to_string())
        ]
    );
    tracker.press(llamatron_names::keys::F2);
    type_name(
        &mut tracker,
        test_names::DAWN,
        file_format::SectionKind::VERSE,
    );
    assert_eq!(
        scene_names(&tracker),
        vec![
            Some(test_names::DAWN.to_string()),
            Some(file_format::SectionKind::VERSE.to_string())
        ]
    );
}

#[test]
fn the_page_follows_its_scene_when_a_move_is_undone_and_redone() {
    let intro = file_format::SectionKind::INTRO;
    let verse = file_format::SectionKind::VERSE;
    let names = |first: &str, second: &str| vec![Some(first.to_string()), Some(second.to_string())];
    let mut tracker = Scenario::TWO_SCENES.with_scene_pasted_below(intro, verse);
    press(&mut tracker, &ArrangeKeys::SCENE_SETTINGS);
    tracker.process_requests();
    let name_row = [labels::MSG_NAME_LABEL];
    go_to(&mut tracker, &name_row);
    let shown_name = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(name_row[0]);
    assert_eq!(scene_names(&tracker), names(verse, intro));
    assert_eq!(shown_name(&tracker).as_deref(), Some(intro));
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(scene_names(&tracker), names(intro, verse));
    assert_eq!(shown_name(&tracker).as_deref(), Some(intro));
    press(&mut tracker, &PageKeys::REDO);
    assert_eq!(scene_names(&tracker), names(verse, intro));
    assert_eq!(shown_name(&tracker).as_deref(), Some(intro));
}

#[test]
fn bksp_on_generators_takes_them_off_the_scene() {
    let mut tracker = Scenario::TWO_SCENES.open();
    let holder = GeneratorHolder::Scene(SceneRef { index: 0 });
    let listed = Data::List(vec![Data::text(label_keys::FILLS)]);
    holder.write(&mut tracker.app, holder.chains_setting(), Some(listed));
    tracker
        .app
        .show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
    tracker.process_requests();
    go_to(&mut tracker, &[labels::MSG_SCENE_SECTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    turn_to_tab(
        &mut tracker,
        llamatron_names::keys::RIGHT,
        labels::MSG_USER_TAB,
    );
    go_down_to(&mut tracker, labels::MSG_GENERATORS_FIELD_LABEL);
    press(&mut tracker, &FieldKeys::CLEAR);
    let song = tracker.app.document.song();
    assert_eq!(holder.written(song, holder.chains_setting()), None);
}

#[test]
fn a_scene_that_cannot_play_says_why() {
    let mut tracker = Scenario::EVERY_CLIP_LOOPS.on_scene(test_names::ONE);
    let shown = named(messages::MSG_PROBLEM_NOTE, &[(fill::PROBLEM, "".into())]);
    // The remarks stand under every setting, below the bottom of 80x24.
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let screen = Screen::of(&tracker);
    assert!(
        screen
            .lines()
            .iter()
            .any(|line| line.starts_with(shown.trim_end())),
        "{:#?}",
        screen.lines()
    );
}

#[test]
fn the_velocity_tab_stores_its_level_in_the_scene() {
    let mut tracker = Scenario::TWO_SCENES.open();
    let holder = GeneratorHolder::Scene(SceneRef { index: 0 });
    let velocity = file_format::TrackSetting::VELOCITY;
    tracker
        .app
        .show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
    tracker.process_requests();
    turn_to_tab(
        &mut tracker,
        llamatron_names::keys::RIGHT,
        labels::MSG_VELOCITY_TAB,
    );
    go_down_to(&mut tracker, labels::MSG_VELOCITY_PERCENT_LABEL);
    press(&mut tracker, &ValueKeys::MORE);
    let stepped = Data::whole(AS_WRITTEN + 1);
    let song = tracker.app.document.song();
    assert_eq!(holder.written(song, velocity), Some(&stepped));
    press(&mut tracker, &ValueKeys::CLEAR);
    let song = tracker.app.document.song();
    assert_eq!(holder.written(song, velocity), None);
}
