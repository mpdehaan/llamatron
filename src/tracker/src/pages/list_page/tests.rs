// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests a list page's Move mode.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::constants::generators;
use llamatron_screen_reader::reader::{go_to, press, Screen};
use llamatron_session::document::addresses::{GeneratorOwner, SceneRef};

use super::ListPage;
use crate::fields::settings_target::set_chains;
use crate::keybindings::{
    GeneratorsPage as GeneratorsKeys, ListPage as ListKeys, MainPage as MainKeys, Page as PageKeys,
};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::pages::arrange::arrange_tabs::chain_names;
use crate::pages::generators::generator_list_page::GeneratorListPage;
use crate::prelude::*;
use crate::testing::scenarios::Scenario;
use crate::testing::test_names;

fn scale_names(tracker: &Tracker) -> Vec<String> {
    let scales = tracker.app.session.document.setlist().items(SetSectionWords::SCALES);
    scales.iter().map(|(name, _)| name.clone()).collect()
}

fn move_with(tracker: &mut Tracker, name: &str, arrows: &[&str]) {
    go_to(tracker, &[name]);
    press(tracker, &ListKeys::MOVE);
    for arrow in arrows {
        tracker.press(arrow);
    }
    press(tracker, &ListKeys::DROP);
}

#[test]
fn a_move_whose_first_carry_is_refused_is_an_undo_step_of_its_own() {
    let third = "third";
    let first = "first";
    let fourth = "fourth";
    let second = "second";
    let mut tracker = Scenario::FOUR_SCALES.open();
    press(&mut tracker, &MainKeys::SCALES);
    move_with(&mut tracker, fourth, &[keys::UP]);
    let after_the_move_before = vec![third, fourth, first, second];
    assert_eq!(scale_names(&tracker), after_the_move_before);
    move_with(&mut tracker, third, &[keys::UP, keys::DOWN]);
    assert_eq!(scale_names(&tracker), vec![fourth, third, first, second]);
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(scale_names(&tracker), after_the_move_before);
}

fn chain_steps(tracker: &Tracker) -> Vec<String> {
    let chain = tracker.app.session.document.setlist().chain(test_names::ALPHA);
    chain.map_or(Vec::new(), |chain| chain.steps().iter().map(|(_, name)| name.clone()).collect())
}

/// On a list the page holds by place, showing zip then climb: it ends in a row that adds, and zip carried down past
/// the end passes climb alone, one undo putting it back.
fn check_carry_by_place(tracker: &mut Tracker, listed: fn(&Tracker) -> Vec<String>) {
    let screen = Screen::of(tracker);
    assert!(screen.place_of(marks::MSG_NEW_ROW).is_some(), "the list ends in a row that adds");
    go_to(tracker, &[test_names::ZIP]);
    assert!(Screen::of(tracker).has_key(&ListKeys::MOVE), "a row moves");
    move_with(tracker, test_names::ZIP, &[keys::DOWN, keys::DOWN]);
    assert_eq!(listed(tracker), [test_names::CLIMB, test_names::ZIP]);
    press(tracker, &PageKeys::UNDO);
    assert_eq!(listed(tracker), [test_names::ZIP, test_names::CLIMB], "one undo puts it back");
}

#[test]
fn a_chains_step_carried_down_passes_the_step_below_and_stops_at_the_end() {
    let mut tracker = Scenario::MIXED_KINDS.on_generators();
    tracker.app.session.document.change_set(|setlist| {
        if let Some(chain) = setlist.chain_mut(test_names::ALPHA) {
            chain.add_step(generators::ARP, test_names::ZIP);
            chain.add_step(generators::DRIFT, test_names::CLIMB);
        }
    });
    go_to(&mut tracker, &[test_names::ALPHA]);
    press(&mut tracker, &GeneratorsKeys::EDIT);
    check_carry_by_place(&mut tracker, chain_steps);
}

fn scene_generators(tracker: &Tracker) -> Vec<String> {
    let chains = GeneratorOwner::Scene(SceneRef { index: 0 }).chains(&tracker.app.session.document);
    chain_names(chains.as_ref())
}

#[test]
fn a_scenes_generator_carried_down_passes_the_one_below_and_stops_at_the_end() {
    let mut tracker = Scenario::MIXED_KINDS.open();
    let holder = GeneratorOwner::Scene(SceneRef { index: 0 });
    let names = [test_names::ZIP, test_names::CLIMB].map(Data::text).to_vec();
    set_chains(&holder, &mut tracker.app, Some(Data::List(names)));
    let page = GeneratorListPage { holder };
    tracker.app.show_page(Box::new(ListPage::new(page)));
    tracker.process_requests();
    check_carry_by_place(&mut tracker, scene_generators);
}
