// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages a set holds drawn from it, for the walks of every page: where each is, a set with a named generator of
//! every kind, and every side and tab of a page clicked as a person clicks it.

use std::path::Path;

use llamatron_model::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_session::document::sound_tabs::mixer_pages;
use llamatron_session::document::Document;

use crate::description::details::UiDetailsDescription;
use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiModeId;
use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::test_window;
use crate::window::input::{
    UiClickCount, UiKeyRegion, UiModifiers, UiPointerButton, UiPointerPress, UiRegionClick,
    UiUserInput,
};
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

/// The details page shown; none on any other page.
fn details(window: &UiWindow) -> Option<UiDetailsDescription> {
    match window.describe_page() {
        UiPageDescription::Details(details) => Some(details),
        _ => None,
    }
}

/// Every page drawn from the set a fixture holds: its File page, its song's, each scene's, track's and clip's, each
/// scale's and each draw's, the Mixers page and each named generator's.
pub fn live_addresses(document: &Document) -> Vec<UiPageAddress> {
    let song = document.song();
    let scenes: Vec<String> =
        (0..song.scenes().len()).map(|index| song.scene_name(index)).collect();
    let tracks: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
    let mut addresses = vec![
        UiPageAddress::SetFile,
        UiPageAddress::Song { name: document.current_song_name().to_string() },
    ];
    addresses.extend(scenes.iter().map(|scene| UiPageAddress::Scene { scene: scene.clone() }));
    addresses.extend(tracks.iter().map(|track| UiPageAddress::Track { track: track.clone() }));
    for (index, scene) in scenes.iter().enumerate() {
        let held = |track: &&String| song.scenes()[index].clip_slot(track).is_some();
        let clips = tracks.iter().filter(held);
        addresses.extend(
            clips.map(|track| UiPageAddress::Clip { track: track.clone(), scene: scene.clone() }),
        );
    }
    let scales = document.names_of(SetSectionWords::SCALES);
    addresses.extend(
        scales.into_iter().map(|name| UiPageAddress::Item { mode: UiModeId::Scales, name }),
    );
    let draw = |name: &&str| UiPageAddress::Item { mode: UiModeId::Draws, name: name.to_string() };
    addresses.extend(DRAW_NAMES.iter().map(draw));
    // The Mixers page shows every mixer, a tab each, whichever mixer's row opens it.
    let mixers = mixer_pages(document).first().map(|page| page.mixer_tab(document).label);
    addresses.extend(mixers.map(|name| UiPageAddress::Item { mode: UiModeId::Mixers, name }));
    let generator = |(name, _)| UiPageAddress::Item { mode: UiModeId::Generators, name };
    addresses.extend(document.setlist().generators_in_order().into_iter().map(generator));
    addresses
}

/// The window on the tests' set at Arrange, then with the keys in the sidebar's list, then on each page drawn from the
/// set, each by its name.
pub fn every_page_window() -> Vec<(String, UiWindow)> {
    let mut sidebar = test_window();
    sidebar.perform(UiUserInput::Region(UiRegionClick { region: UiKeyRegion::List }));
    let mut windows = vec![
        (format!("{:?}", UiPageAddress::Arrange), test_window()),
        (format!("{:?}", UiKeyRegion::List), sidebar),
    ];
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    for address in live_addresses(&document) {
        let mut opened = test_window();
        assert!(opened.open(address.clone()), "{address:?} opens");
        windows.push((format!("{address:?}"), opened));
    }
    windows
}

/// A fixture with a named generator of every kind added, as the sidebar's Generators adds one.
pub fn with_every_generator(mut document: Document) -> Document {
    for entry in GENERATOR_REGISTRY {
        let name = format!("{} {ADDED_GENERATOR}", entry.name);
        document.add_generator(entry.section, &name).expect("a generator is added");
        document.record_edit();
    }
    document
}

/// A side or a tab of the page shown clicked, as a person's mouse clicks it: the page stays, drawn from the set on that
/// side or tab, never Arrange in its place (a track's Instrument side once closed its page on any set but the tests' own).
pub fn click_tab(window: &mut UiWindow, title: &str) {
    let address = window.page_address().clone();
    let page = details(window).unwrap_or_else(|| panic!("{address:?} is drawn from the set"));
    let mut labels = page.sides.iter().chain(&page.tabs);
    let label = labels.find(|label| label.title == title).expect("the side or tab is shown");
    window.perform(UiUserInput::Pointer(UiPointerPress {
        target: label.target,
        button: UiPointerButton::Main,
        clicks: UiClickCount::Single,
        modifiers: UiModifiers::default(),
    }));
    let shown = details(window).unwrap_or_else(|| panic!("{address:?} on {title} is not drawn"));
    let mut labels = shown.sides.iter().chain(&shown.tabs);
    let is_chosen = labels.any(|label| label.title == title && label.is_chosen);
    assert!(*window.page_address() == address && is_chosen, "{address:?}: {title} closes the page");
}

/// Every tab of the page shown, on each of its sides, each side and tab clicked in turn as a person does, by its
/// title; one of None for a page of no tabs.
pub fn every_tab(window: &mut UiWindow) -> Vec<Option<String>> {
    let sides = details(window).map(|page| page.sides).unwrap_or_default();
    let sides: Vec<Option<String>> = match sides.is_empty() {
        true => vec![None],
        false => sides.into_iter().map(|side| Some(side.title)).collect(),
    };
    let mut titles = Vec::new();
    for side in sides {
        if let Some(side) = &side {
            click_tab(window, side);
        }
        let tabs = details(window).map(|page| page.tabs).unwrap_or_default();
        for tab in tabs {
            click_tab(window, &tab.title);
            titles.push(Some(tab.title));
        }
    }
    if titles.is_empty() {
        titles.push(None);
    }
    titles
}
