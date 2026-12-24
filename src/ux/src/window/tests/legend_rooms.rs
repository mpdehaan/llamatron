// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The room of each page's legend: the longest legend a place of the page has, and no longer, the same on every tab of
//! the page, so that the legend's line stays where it is wherever the cursor goes.

use std::collections::BTreeSet;

use super::*;
use crate::description::legend::UiLegendKey;
use crate::testing::live_pages::{
    details, every_tab, live_addresses, open_page, window_with_every_generator,
};
use crate::testing::press_keys;

/// The keys of a legend, each once, whatever its order.
type UiLegendKeySet = BTreeSet<String>;

fn keys_of(legend: &[UiLegendKey]) -> UiLegendKeySet {
    legend.iter().map(|key| format!("{} {}", key.keys, key.title)).collect()
}

fn rooms(window: &UiWindow) -> BTreeSet<UiLegendKeySet> {
    window.legend_rooms().iter().map(|legend| keys_of(legend)).collect()
}

/// The legends the tab shown has: with the cursor on each of its places over its drawing, and on each line of the
/// drawing, which Down goes to one after another.
fn legends_on_tab(window: &mut UiWindow) -> BTreeSet<UiLegendKeySet> {
    let mut legends = BTreeSet::new();
    let places = window.describe_page().places().into_iter().map(|(_, place)| place);
    for place in places.filter(|place| !matches!(place, Focus::Section(_) | Focus::GridCell)) {
        window.session.navigation.trail_mut().top_mut().cursor = Some(place);
        legends.insert(keys_of(&window.page_legend()));
    }
    let is_drawn =
        details(window).is_some_and(|page| page.grid.is_some() || !page.sections.is_empty());
    let mut was_shown = None;
    while is_drawn && was_shown.as_ref() != Some(&window.shown_visit()) {
        was_shown = Some(window.shown_visit());
        press_keys(window, &[Key::Down]);
        legends.insert(keys_of(&window.page_legend()));
    }
    legends
}

/// The legends of the page shown, on every tab, each tab having the same rooms.
fn legends_on_page(window: &mut UiWindow) -> BTreeSet<UiLegendKeySet> {
    let (address, roomed) = (window.page_address().clone(), rooms(window));
    let mut legends = BTreeSet::new();
    for tab in every_tab(window) {
        window.session.navigation.trail_mut().top_mut().show_tab(tab);
        assert_eq!(rooms(window), roomed, "{address:?}: the rooms on {tab:?}");
        legends.extend(legends_on_tab(window));
    }
    legends
}

/// What is wrong with the rooms of the page shown: a legend with a key that no room is for, or a room longer than every
/// legend.
fn room_faults(window: &UiWindow, legends: &BTreeSet<UiLegendKeySet>) -> Vec<String> {
    let (address, rooms) = (window.page_address(), rooms(window));
    let without = legends
        .iter()
        .filter(|legend| !legend.is_empty() && !rooms.iter().any(|room| room.is_superset(legend)))
        .map(|legend| format!("{address:?} has no room for {legend:?}"));
    let unused = rooms
        .iter()
        .filter(|room| !legends.contains(*room))
        .map(|room| format!("no place of {address:?} has the legend {room:?}"));
    without.chain(unused).collect()
}

#[test]
fn every_page_has_room_for_the_longest_legend_of_its_places_and_no_more() {
    let mut window = window_with_every_generator();
    let mut faults = Vec::new();
    for address in live_addresses(&window.session.document) {
        open_page(&mut window, &address);
        let legends = legends_on_page(&mut window);
        open_page(&mut window, &address);
        faults.extend(room_faults(&window, &legends));
    }
    window.perform(choose(Command::SongWizard));
    let legends = legends_on_page(&mut window);
    faults.extend(room_faults(&window, &legends));
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn arrange_has_room_for_its_longest_legend_stopped_or_playing() {
    let mut window = window_with_every_generator();
    let roomed = rooms(&window);
    let mut legends = legends_on_tab(&mut window);
    window.perform(choose(Command::Play));
    assert_eq!(rooms(&window), roomed, "the rooms while the song plays");
    legends.extend(legends_on_tab(&mut window));
    assert_eq!(room_faults(&window, &legends), Vec::<String>::new());
}
