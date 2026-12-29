// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The room of each page's legend: the longest legend a place of the page has, and no longer, the same on every tab of
//! the page, so that the legend's line stays where it is wherever the cursor goes.

use std::collections::BTreeSet;

use llamatron_model::pages::track_half::TrackHalf;

use super::*;
use crate::description::legend::UiLegendKey;
use crate::testing::constants::{ENGINE_FIELD, TEST_TRACK};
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
        legends.insert(keys_of(&window.legend().keys));
    }
    let is_drawn =
        details(window).is_some_and(|page| page.grid.is_some() || !page.sections.is_empty());
    let mut was_shown = None;
    while is_drawn && was_shown.as_ref() != Some(&window.shown_visit()) {
        was_shown = Some(window.shown_visit());
        press_keys(window, &[Key::Down]);
        legends.insert(keys_of(&window.legend().keys));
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
    let address = window.page_address();
    let unused = rooms(window)
        .into_iter()
        .filter(|room| !legends.contains(room))
        .map(|room| format!("no place of {address:?} has the legend {room:?}"));
    legends_without_room(window, legends).into_iter().chain(unused).collect()
}

/// Each legend of the page shown with a key that no room is for.
fn legends_without_room(window: &UiWindow, legends: &BTreeSet<UiLegendKeySet>) -> Vec<String> {
    let (address, rooms) = (window.page_address(), rooms(window));
    legends
        .iter()
        .filter(|legend| !legend.is_empty() && !rooms.iter().any(|room| room.is_superset(legend)))
        .map(|legend| format!("{address:?} has no room for {legend:?}"))
        .collect()
}

/// Whether a page is a sound's, an instrument's or a mixer's, whose room is for the legends that an instrument's page has
/// on every engine.
fn is_sounds(address: &PageAddress) -> bool {
    matches!(
        address,
        PageAddress::Track { half: TrackHalf::Instrument, .. }
            | PageAddress::Item { mode: SidebarMode::Mixers, .. }
    )
}

/// Whether a page is a generator's, whose room is for the legends that some generator's page has.
fn is_generators(address: &PageAddress) -> bool {
    matches!(address, PageAddress::Item { mode: SidebarMode::Generators, .. })
}

/// An instrument's page and each mixer's have the same rooms, so that what is over the legend is as tall on all of them.
#[test]
fn every_page_of_a_sound_has_the_same_rooms() {
    let mut window = window_with_every_generator();
    let addresses = live_addresses(&window.session.document);
    let mut roomed: Vec<(PageAddress, BTreeSet<UiLegendKeySet>)> = Vec::new();
    for address in addresses.into_iter().filter(is_sounds) {
        open_page(&mut window, &address);
        roomed.push((address, rooms(&window)));
    }
    let is_mixers = |address: &PageAddress| matches!(address, PageAddress::Item { .. });
    assert!(roomed.iter().any(|(address, _)| is_mixers(address)), "a mixer's page is among them");
    let instruments = roomed.iter().find(|(address, _)| !is_mixers(address));
    let (_, expected) = instruments.expect("an instrument's page is among them");
    for (address, rooms) in &roomed {
        assert_eq!(rooms, expected, "{address:?}");
    }
}

#[test]
fn every_page_has_room_for_the_longest_legend_of_its_places_and_no_more() {
    let mut window = window_with_every_generator();
    let mut faults = Vec::new();
    for address in live_addresses(&window.session.document) {
        open_page(&mut window, &address);
        let legends = legends_on_page(&mut window);
        open_page(&mut window, &address);
        faults.extend(if is_sounds(&address) || is_generators(&address) {
            legends_without_room(&window, &legends)
        } else {
            room_faults(&window, &legends)
        });
    }
    window.perform(choose(Command::SongWizard));
    let legends = legends_on_page(&mut window);
    faults.extend(room_faults(&window, &legends));
    assert!(faults.is_empty(), "{faults:#?}");
}

/// An instrument's page put on each engine its Engine offers has the same rooms on all of them, for the longest legend
/// that one of them has.
#[test]
fn an_instruments_page_has_room_for_the_longest_legend_of_every_engine() {
    let with_engines_shown = || {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
        assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
        reader
    };
    let first = with_engines_shown();
    let roomed = rooms(first.window());
    let mut legends = BTreeSet::new();
    for engine in first.subwindow_rows() {
        let mut reader = with_engines_shown();
        assert!(reader.click_subwindow_row(&engine), "{engine} is offered");
        assert_eq!(rooms(reader.window()), roomed, "the rooms on {engine}");
        legends.extend(legends_on_page(&mut reader.into_window()));
    }
    assert_eq!(legends_without_room(first.window(), &legends), Vec::<String>::new());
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
