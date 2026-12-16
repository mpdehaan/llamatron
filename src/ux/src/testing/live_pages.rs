// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages a set holds drawn from it, for the walks of every page: where each is, a set with a named generator of
//! every kind, and every side and tab of a page clicked as a person clicks it.

use std::path::Path;

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::sound_tabs::mixer_tabs;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;

use crate::description::details::UiDetailsDescription;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::{click_on, test_window};
use crate::window::input::{UiClickCount, UiRegionClick, UiUserInput};
use crate::window::UiWindow;

/// The details page shown; none on any other page.
fn details(window: &UiWindow) -> Option<UiDetailsDescription> {
    match &*window.describe_page() {
        UiPageDescription::Details(details) => Some(UiDetailsDescription::clone(details)),
        _ => None,
    }
}

/// Every page drawn from the set a fixture holds: the set's page, each scene's, track's and clip's, each
/// scale's and each draw's, the Mixers page, each named generator's and each pattern's.
pub fn live_addresses(document: &Document) -> Vec<PageAddress> {
    let song = document.song();
    let tracks = song.track_ids();
    let mut addresses = vec![PageAddress::SetFile];
    addresses.extend(song.scenes().iter().map(|scene| PageAddress::Scene { scene: scene.id() }));
    addresses.extend(tracks.iter().map(|track| PageAddress::Track { track: *track }));
    for scene in song.scenes() {
        let clips = tracks.iter().filter(|track| scene.clip_slot(**track).is_some());
        addresses.extend(clips.map(|track| PageAddress::Clip { track: *track, scene: scene.id() }));
    }
    let scales = document.setlist().names_of(SetSectionWords::SCALES);
    addresses.extend(
        scales.into_iter().map(|name| PageAddress::Item { mode: SidebarMode::Scales, name }),
    );
    let draw = |name: &&str| PageAddress::Item { mode: SidebarMode::Draws, name: name.to_string() };
    addresses.extend(DRAW_NAMES.iter().map(draw));
    // The Mixers page shows every mixer, a tab each, whichever mixer's row opens it.
    let mixers = mixer_tabs(document.scope()).into_iter().next().map(|tab| tab.name.label());
    addresses.extend(mixers.map(|name| PageAddress::Item { mode: SidebarMode::Mixers, name }));
    let generator = |(name, _)| PageAddress::Item { mode: SidebarMode::Generators, name };
    addresses.extend(document.setlist().generators_in_order().into_iter().map(generator));
    let patterns = document.setlist().names_of(SetSectionWords::PATTERNS);
    addresses.extend(patterns.iter().map(|name| PageAddress::pattern(name)));
    addresses
}

/// The window on the tests' set at Arrange, then with the keys in the sidebar's list, then on each page drawn from the
/// set, each by its name, the set's file read once.
pub fn every_page_window() -> Vec<(String, UiWindow)> {
    let mut sidebar = test_window();
    sidebar.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    let mut windows = vec![
        (format!("{:?}", PageAddress::Arrange), test_window()),
        (format!("{:?}", KeyRegion::List), sidebar),
    ];
    let path = Path::new(TEST_SET);
    let document = Document::open(path).expect("the tests' set opens");
    for address in live_addresses(&document) {
        let set = Document::new(document.setlist().clone(), Some(path.to_path_buf()));
        let mut opened = UiWindow::new(SetSession::new(set));
        assert!(opened.open(address.clone()), "{address:?} opens");
        windows.push((format!("{address:?}"), opened));
    }
    windows
}

/// A fixture with a named generator of every kind added, as the sidebar's Generators adds one.
pub fn with_every_generator(mut document: Document) -> Document {
    for entry in GENERATOR_REGISTRY {
        let name = format!("{} {ADDED_GENERATOR}", entry.name);
        let added = document.change_whole_set(|scope, _| scope.setlist.add_generator(entry, &name));
        added.expect("a generator is added");
        document.record_edit();
    }
    document
}

/// A side or a tab of the page shown clicked, as a person's mouse clicks it: the page stays, drawn from the set on that
/// side or tab, never Arrange in its place (a track's Instrument side once closed its page on any set but the tests' own).
pub fn click_tab(window: &mut UiWindow, title: &str) {
    let address = window.page_address().clone();
    let page = details(window).unwrap_or_else(|| panic!("{address:?} is drawn from the set"));
    let mut labels = page.sides.labels.iter().chain(&page.tabs.labels);
    let label = labels.find(|label| label.title == title).expect("the side or tab is shown");
    click_on(window, label.target, UiClickCount::Single);
    let shown = details(window).unwrap_or_else(|| panic!("{address:?} on {title} is not drawn"));
    let mut labels = shown.sides.labels.iter().chain(&shown.tabs.labels);
    let is_chosen = labels.any(|label| label.title == title && label.is_chosen);
    assert!(*window.page_address() == address && is_chosen, "{address:?}: {title} closes the page");
}

/// Every tab of the page shown, on each of its sides, each side and tab clicked in turn as a person does, by its
/// title, and given by its name; one of None for a page of no tabs.
pub fn every_tab(window: &mut UiWindow) -> Vec<Option<TabName>> {
    let sides = details(window).map(|page| page.sides.labels).unwrap_or_default();
    let sides: Vec<Option<String>> = match sides.is_empty() {
        true => vec![None],
        false => sides.into_iter().map(|side| Some(side.title)).collect(),
    };
    let mut titles = Vec::new();
    for side in sides {
        if let Some(side) = &side {
            click_tab(window, side);
        }
        let tabs = details(window).map(|page| page.tabs.labels).unwrap_or_default();
        for tab in tabs {
            click_tab(window, &tab.title);
            titles.push(tab.name);
        }
    }
    if titles.is_empty() {
        titles.push(None);
    }
    titles
}
