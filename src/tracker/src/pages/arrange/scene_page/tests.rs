// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the scene page.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::{AsPlain as _, PlainValue};
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::scene;
use llamatron_model::objects::scene::settings::DEFAULT_REPEAT;
use llamatron_screen_reader::reader::{go_down_to, go_to, press, turn_to_tab, Screen};
use llamatron_session::document::settings::sorted_names;
use llamatron_session::document::Document;
use llamatron_strings::legends;
use llamatron_strings::shown::percent;

use super::*;
use crate::fields::field_page::FieldPage;
use crate::fields::pickers::groove_names;
use crate::keybindings::{
    ArrangePage as ArrangeKeys, FieldPage as FieldKeys, Page as PageKeys, ValueField as ValueKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::sets::read_set;
use crate::testing::{test_names, type_name, LARGE_HEIGHT, LARGE_WIDTH};

fn scene_names(tracker: &Tracker) -> Vec<Option<String>> {
    tracker
        .app
        .session
        .document
        .song()
        .scenes()
        .iter()
        .map(|scene| scene.own(&scene::NAME))
        .collect()
}

#[test]
fn a_scene_with_no_tempo_of_its_own_shows_the_songs_as_a_percent_as_entry_does() {
    let mut tracker = Scenario::TWO_SCENES.on_scene(file_format::SectionKindWords::INTRO);
    go_to(&mut tracker, &[labels::MSG_TEMPO_LABEL]);
    let shown = Screen::of(&tracker).value_at_cursor(labels::MSG_TEMPO_LABEL).unwrap_or_default();
    assert!(shown.starts_with(&percent(UNCHANGED_PERCENT)), "{shown}");
    assert!(!shown.ends_with(marks::MSG_FROM_SONG_SHOWN), "{shown}");
}

#[test]
fn a_fraction_typed_into_the_tempo_percent_is_taken_as_typed() {
    let mut tracker = Scenario::TWO_SCENES.on_scene(file_format::SectionKindWords::INTRO);
    go_to(&mut tracker, &[labels::MSG_TEMPO_LABEL]);
    press(&mut tracker, &FieldKeys::ENTER);
    let (top, bottom) = (175, 2);
    let fraction = Rational::new(top, bottom);
    type_name(&mut tracker, &UNCHANGED_PERCENT.to_string(), &fraction.to_string());
    let tempo = tracker.app.session.document.song().scenes()[0].own(&scene::TEMPO);
    assert_eq!(tempo, Some(fraction));
}

#[test]
fn the_legend_reads_enter_on_the_name_as_rename() {
    let mut tracker = Scenario::TWO_SCENES.on_scene(file_format::SectionKindWords::INTRO);
    go_to(&mut tracker, &[labels::MSG_NAME_LABEL]);
    let screen = Screen::of(&tracker);
    assert!(
        screen.has_key_labeled(&FieldKeys::ENTER, legends::LegendWord::RENAME),
        "{:#?}",
        screen.legend()
    );
}

#[test]
fn enter_on_the_name_renames_the_scene_and_refuses_a_taken_name() {
    let mut tracker = Scenario::TWO_SCENES.on_scene(file_format::SectionKindWords::INTRO);
    let name = [labels::MSG_NAME_LABEL];
    go_to(&mut tracker, &name);
    press(&mut tracker, &FieldKeys::ENTER);
    type_name(&mut tracker, file_format::SectionKindWords::INTRO, test_names::DAWN);
    assert_eq!(
        scene_names(&tracker),
        vec![
            Some(test_names::DAWN.to_string()),
            Some(file_format::SectionKindWords::VERSE.to_string())
        ]
    );
    press(&mut tracker, &FieldKeys::RENAME);
    type_name(&mut tracker, test_names::DAWN, file_format::SectionKindWords::VERSE);
    assert_eq!(
        scene_names(&tracker),
        vec![
            Some(test_names::DAWN.to_string()),
            Some(file_format::SectionKindWords::VERSE.to_string())
        ]
    );
}

#[test]
fn the_page_follows_its_scene_when_a_move_is_undone_and_redone() {
    let intro = file_format::SectionKindWords::INTRO;
    let verse = file_format::SectionKindWords::VERSE;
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
    let holder = GeneratorOwner::Scene(SceneRef { index: 0 });
    let listed = Data::List(vec![Data::text(test_names::FILLS)]);
    holder.set_chains(&mut tracker.app, Some(listed));
    tracker.app.show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
    tracker.process_requests();
    go_to(&mut tracker, &[labels::MSG_SCENE_SECTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    turn_to_tab(&mut tracker, crate::keys::constants::keys::RIGHT, labels::MSG_USER_TAB);
    go_down_to(&mut tracker, labels::MSG_GENERATORS_FIELD_LABEL);
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(holder.chains(&tracker.app.session.document), None);
}

#[test]
fn a_scene_that_cannot_play_says_why() {
    let mut tracker = Scenario::EVERY_CLIP_LOOPS.on_scene(test_names::ONE);
    let shown = named(messages::MSG_PROBLEM_NOTE, &[(fill::PROBLEM, "".into())]);
    // The remarks stand under every setting, below the bottom of 80x24.
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let screen = Screen::of(&tracker);
    assert!(
        screen.lines().iter().any(|line| line.starts_with(shown.trim_end())),
        "{:#?}",
        screen.lines()
    );
}

#[test]
fn the_velocity_tab_stores_its_level_in_the_scene() {
    let mut tracker = Scenario::TWO_SCENES.open();
    tracker.app.show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
    tracker.process_requests();
    turn_to_tab(&mut tracker, crate::keys::constants::keys::RIGHT, labels::MSG_VELOCITY_TAB);
    go_down_to(&mut tracker, labels::MSG_VELOCITY_PERCENT_LABEL);
    press(&mut tracker, &ValueKeys::MORE);
    let stepped = UNCHANGED_PERCENT + 1;
    let scene_velocity =
        |tracker: &Tracker| tracker.app.session.document.song().scenes()[0].own(&scene::VELOCITY);
    assert_eq!(scene_velocity(&tracker), Some(stepped));
    press(&mut tracker, &ValueKeys::CLEAR);
    assert_eq!(scene_velocity(&tracker), None);
}

#[test]
fn a_draws_switch_on_the_reset_draws_tab_stores_its_name_and_a_draw_without_values_has_none() {
    let document = Document::new(read_set("pages/draw_uses.yml"), None);
    let mut tracker = Tracker::new(document);
    tracker.app.show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
    tracker.process_requests();
    turn_to_tab(&mut tracker, crate::keys::constants::keys::RIGHT, labels::MSG_RESET_DRAWS_TAB);
    let label = |draw: &str| named(labels::MSG_RESET_LABEL, &[(fill::NAME, draw.into())]);
    assert!(Screen::of(&tracker).row_with(&label("BD")).is_none(), "BD holds no values");
    go_down_to(&mut tracker, &label("AD"));
    press(&mut tracker, &ValueKeys::TOGGLE);
    let reset = |tracker: &Tracker| {
        tracker.app.session.document.song().scenes()[0].own(&scene::RESET_DRAWS)
    };
    assert_eq!(reset(&tracker), Some(vec!["AD".to_string()]));
    press(&mut tracker, &ValueKeys::TOGGLE);
    assert_eq!(reset(&tracker), None);
}

#[test]
fn bksp_on_repeat_brings_back_the_default_and_its_legend_says_which() {
    let mut tracker = Scenario::TWO_SCENES.open();
    tracker.app.show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
    tracker.process_requests();
    go_to(&mut tracker, &[labels::MSG_REPEAT_LABEL]);
    press(&mut tracker, &ValueKeys::MORE);
    let repeat =
        |tracker: &Tracker| tracker.app.session.document.song().scenes()[0].own(&scene::REPEAT);
    assert_eq!(repeat(&tracker), Some(DEFAULT_REPEAT + 1));
    let default = DEFAULT_REPEAT.to_string();
    assert!(Screen::of(&tracker).has_key_labeled(&ValueKeys::CLEAR, legends::LegendWord::RESET));
    press(&mut tracker, &ValueKeys::CLEAR);
    assert_eq!(repeat(&tracker), None);
    let shown = Screen::of(&tracker).value_at_cursor(labels::MSG_REPEAT_LABEL);
    assert_eq!(shown, Some(default));
    assert!(!Screen::of(&tracker).has_key(&ValueKeys::CLEAR), "Bksp offered at the default");
}

/// A scene's Groove shows the song's groove while it chooses none, and steps from it to off and on through every groove
/// in name order, off stored as no groove and the song's given back by stepping before off.
#[test]
fn groove_steps_through_the_songs_off_and_the_grooves() {
    let mut tracker = Scenario::TWO_SCENES.open();
    tracker.app.show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
    tracker.process_requests();
    let label = labels::MSG_GROOVE_LABEL;
    let groove = |tracker: &Tracker| {
        let scene = &tracker.app.session.document.song().scenes()[0];
        scene.own(&scene::GROOVE).map(|groove| groove.to_plain())
    };
    let shown = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label).unwrap_or_default();
    let first_groove = sorted_names(&groove_names(&tracker.app))[0].clone();
    go_to(&mut tracker, &[label]);
    assert!(
        shown(&tracker).contains(labels::MSG_SONG_OPTION.trim_matches(['(', ')'])),
        "{}",
        shown(&tracker)
    );
    press(&mut tracker, &ValueKeys::MORE);
    assert_eq!(groove(&tracker), Some(PlainValue::Flag(false)));
    assert!(shown(&tracker).starts_with(marks::MSG_GROOVE_OFF_SHOWN), "{}", shown(&tracker));
    press(&mut tracker, &ValueKeys::MORE);
    assert_eq!(groove(&tracker), Some(PlainValue::Text(first_groove.clone())));
    assert!(shown(&tracker).starts_with(&first_groove));
    press(&mut tracker, &ValueKeys::LESS);
    press(&mut tracker, &ValueKeys::LESS);
    assert_eq!(groove(&tracker), None);
}
