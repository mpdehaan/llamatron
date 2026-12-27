// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages a set holds drawn from it, for the walks of every page: where each is, a set with a named generator of
//! every kind, and every side and tab of a page clicked as a person clicks it.

use std::path::Path;

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::testing::fixtures::with_fixed_random;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use llamatron_model::objects::generators::chords::MSG_MODE_LABEL;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::own_editors::OwnEditor;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::PageName;

use crate::description::details::UiDetailsDescription;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::{click_on, test_window, UiDescriptionReader};
use crate::window::input::{UiChosenAction, UiClickCount, UiRegionClick, UiUserInput};
use crate::window::UiWindow;

/// The details page shown; none on any other page.
pub fn details(window: &UiWindow) -> Option<UiDetailsDescription> {
    match &*window.describe_page() {
        UiPageDescription::Details(details) => Some(UiDetailsDescription::clone(details)),
        _ => None,
    }
}

/// Every page drawn from the set a fixture has: the set's page, each scene's, each track's Track and Instrument
/// pages, each clip's, each scale's, each groove's and each draw's, the Mixers page, each named generator's and each
/// pattern's.
pub fn live_addresses(document: &Document) -> Vec<PageAddress> {
    let song = document.song();
    let tracks = song.track_ids();
    let mut addresses = vec![PageAddress::SetFile];
    addresses.extend(song.scenes().iter().map(|scene| PageAddress::Scene { scene: scene.id() }));
    for half in TrackHalf::ALL {
        addresses.extend(tracks.iter().map(|&track| PageAddress::Track { track, half }));
    }
    for scene in song.scenes() {
        let clips = tracks.iter().filter(|track| scene.clip_slot(**track).is_some());
        addresses.extend(clips.map(|track| PageAddress::Clip { track: *track, scene: scene.id() }));
    }
    for (mode, section) in [
        (SidebarMode::Scales, SetSectionWords::SCALES),
        (SidebarMode::Grooves, SetSectionWords::GROOVES),
    ] {
        let names = document.setlist().names_of(section);
        addresses.extend(names.into_iter().map(|name| PageAddress::Item { mode, name }));
    }
    let draw = |name: &&str| PageAddress::Item { mode: SidebarMode::Draws, name: name.to_string() };
    addresses.extend(DRAW_NAMES.iter().map(draw));
    // The Mixers page shows every mixer, a tab each, whichever mixer's row opens it.
    let mixers = PageObject::Mixers;
    let first = Page::of(&mixers).shown_tab(&mixers, document.scope(), None);
    let mixer = |tab: TabName| PageAddress::Item { mode: SidebarMode::Mixers, name: tab.label() };
    addresses.extend(first.map(mixer));
    let generator = |(name, _)| PageAddress::Item { mode: SidebarMode::Generators, name };
    addresses.extend(document.setlist().generators_in_order().into_iter().map(generator));
    let patterns = document.setlist().names_of(SetSectionWords::PATTERNS);
    addresses.extend(patterns.iter().map(|name| PageAddress::pattern(name)));
    addresses
}

/// The first page of each kind a set holds: a track's two apart, and each of the sidebar's modes' items'.
pub fn address_of_each_kind(document: &Document) -> Vec<PageAddress> {
    let kind = |address: &PageAddress| match address {
        PageAddress::Item { mode, .. } => format!("{mode:?}"),
        PageAddress::Track { half, .. } => format!("{half:?}"),
        other => format!("{:?}", std::mem::discriminant(other)),
    };
    let mut kinds = Vec::new();
    let mut addresses = live_addresses(document);
    addresses.retain(|address| {
        let is_new = !kinds.contains(&kind(address));
        kinds.push(kind(address));
        is_new
    });
    addresses
}

/// The window on the tests' set at Arrange, then with the keys in the sidebar's list, then on one page of each kind the
/// set has, each by its name, the set's file read once.
#[expect(clippy::expect_used, reason = "the tests' set opens")]
pub fn window_on_each_kind_of_page() -> Vec<(String, UiWindow)> {
    let mut sidebar = test_window();
    sidebar.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::List }));
    let mut windows = vec![
        (format!("{:?}", PageAddress::Arrange), test_window()),
        (format!("{:?}", KeyRegion::List), sidebar),
    ];
    let path = Path::new(TEST_SET);
    let document = Document::open(path).expect("the tests' set opens");
    for address in address_of_each_kind(&document) {
        let set = Document::new(document.setlist().clone(), Some(path.to_path_buf()));
        let mut opened = UiWindow::new(SetSession::new(set));
        assert!(opened.open(address.clone()), "{address:?} opens");
        windows.push((format!("{address:?}"), opened));
    }
    windows
}

/// The mixers' page on the first submixer's tab.
pub fn on_first_mixer() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    open_first_mixer(&mut reader);
    reader
}

/// Open the mixers' page on the first submixer's tab.
#[expect(clippy::expect_used, reason = "every set has a mixer")]
pub fn open_first_mixer(reader: &mut UiDescriptionReader) {
    assert!(reader.click_mode(PageName::MIXERS), "the Mixers mode is shown");
    let first = reader.sidebar_rows().first().cloned().expect("the sidebar lists the mixers");
    assert!(reader.click(&first, UiClickCount::Single), "the first mixer's page opens");
}

/// The tests' set with a named generator of every kind added, what it draws at random the same in every run.
#[expect(clippy::expect_used, reason = "the tests' set opens")]
fn test_set_with_every_generator() -> Document {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    with_fixed_random(with_every_generator(document))
}

/// The window as it starts on the tests' set with a named generator of every kind added, on Arrange.
pub fn window_with_every_generator() -> UiWindow {
    UiWindow::new(SetSession::new(test_set_with_every_generator()))
}

/// The address of every page of that set: each drawn from the set, and the song wizard's on the song it starts with.
pub fn every_page_address() -> Vec<PageAddress> {
    let document = test_set_with_every_generator();
    let mut addresses = live_addresses(&document);
    let mut window = UiWindow::new(SetSession::new(document));
    window.perform(UiUserInput::Action(UiChosenAction { action: Command::SongWizard }));
    addresses.push(window.page_address().clone());
    addresses
}

/// The editor of the setting the page shown edits as a row of its own; none for any other page.
pub fn shown_editor(window: &UiWindow) -> Option<&'static OwnEditor> {
    window.page_address().edited_setting()?.editor()
}

/// Open Arrange, or a page of the window's set over it, the keys on it.
pub fn open_page(window: &mut UiWindow, address: &PageAddress) {
    window.perform(UiUserInput::Action(UiChosenAction { action: Command::BackToArrange }));
    let is_shown = window.page_address() == address || window.open(address.clone());
    assert!(is_shown, "{address:?} opens");
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::Page }));
}

/// The key that steps a Chords' Mode from the one it starts in to Progression.
const TO_PROGRESSION_KEY: Key = Key::Character('[');

/// The name of the generator of a kind that a set with a generator of every kind has added.
pub fn added_generator_name(kind: &str) -> String {
    format!("{kind} {ADDED_GENERATOR}")
}

/// A reader of the window on the tests' set with a generator of every kind added, the page of a kind's open.
pub fn reader_on_generator(kind: &str) -> UiDescriptionReader {
    let mut window = window_with_every_generator();
    let address =
        PageAddress::Item { mode: SidebarMode::Generators, name: added_generator_name(kind) };
    assert!(window.open(address), "the {kind}'s page opens");
    UiDescriptionReader::of(window)
}

/// A reader of a window on a fixture with a generator of every kind added, its Chords' page open and its Mode stepped
/// to Progression, which shows the progression and its Every.
pub fn reader_on_progression(document: Document) -> UiDescriptionReader {
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let name = added_generator_name(generators::CHORDS);
    let address = PageAddress::Item { mode: SidebarMode::Generators, name };
    assert!(window.open(address), "the Chords' page opens");
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.move_to(MSG_MODE_LABEL), "the cursor reaches Mode");
    reader.press(TO_PROGRESSION_KEY);
    reader
}

/// A fixture with a named generator of every kind added, as the sidebar's Generators adds one.
#[expect(clippy::expect_used, reason = "a set takes a generator of every kind")]
pub fn with_every_generator(mut document: Document) -> Document {
    for entry in GENERATOR_REGISTRY {
        let name = added_generator_name(entry.name);
        let added = document.change_whole_set(|scope, _| scope.setlist.add_generator(entry, &name));
        added.expect("a generator is added");
        document.record_edit();
    }
    document
}

/// A tab of the page shown clicked, as a person's mouse clicks it: the page stays, drawn from the set on that tab, never
/// Arrange in its place (a track's Instrument page once closed its page on any set but the tests' own).
#[expect(clippy::expect_used, clippy::panic, reason = "a test names a tab the page shows")]
pub fn click_tab(window: &mut UiWindow, title: &str) {
    let address = window.page_address().clone();
    let page = details(window).unwrap_or_else(|| panic!("{address:?} is drawn from the set"));
    let label =
        page.tabs.labels.iter().find(|label| label.title == title).expect("the tab is shown");
    click_on(window, label.target, UiClickCount::Single);
    let shown = details(window).unwrap_or_else(|| panic!("{address:?} on {title} is not drawn"));
    let is_chosen = shown.tabs.labels.iter().any(|label| label.title == title && label.is_chosen);
    assert!(*window.page_address() == address && is_chosen, "{address:?}: {title} closes the page");
}

/// Every tab of the page shown, each clicked in turn as a person does, by its title, and given by its name; one of
/// None for a page of no tabs.
pub fn every_tab(window: &mut UiWindow) -> Vec<Option<TabName>> {
    let mut titles = Vec::new();
    let tabs = details(window).map(|page| page.tabs.labels).unwrap_or_default();
    for tab in tabs {
        click_tab(window, &tab.title);
        titles.push(tab.name);
    }
    if titles.is_empty() {
        titles.push(None);
    }
    titles
}
