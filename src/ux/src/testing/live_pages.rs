// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages of a set drawn from it, for the walks of every page: where each is, a clip's generators, and every side and
//! tab of a page clicked as a person clicks it.

use std::path::Path;

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::testing::found::{scene_named, track_named};
use llamatron_document::Document;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::addresses::{ClipRef, GeneratorOwner};
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::pages::lists::ListedRow;
use llamatron_model::pages::own_editors::OwnEditor;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_strings::labels::PageName;

use crate::description::details::UiDetailsDescription;
use crate::description::page::UiPageDescription;
use crate::testing::constants::{TEST_SCENE, TEST_SET, TEST_TRACK};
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

/// Whether a page is on the glass, with the legend under it and its picture in the corner, and not in a window of
/// settings over another page.
pub fn is_on_glass(address: &PageAddress, document: &Document) -> bool {
    let object = address.page_object(document.scope());
    object.and_then(|object| Page::window_title(&object)).is_none()
}

/// The page shown, else the one under the window of settings shown.
pub fn page_on_glass(window: &UiWindow) -> PageAddress {
    window.page_address().on_glass()
}

/// The windows of settings that a page opens over itself.
fn window_addresses(page: &PageAddress, document: &Document) -> Vec<PageAddress> {
    let scope = document.scope();
    let object = page.page_object(scope);
    let windows = object.map(|object| Page::of(&object).tab_windows(&object, scope));
    let address = |tab| PageAddress::Window { over: Box::new(page.clone()), tab };
    windows.into_iter().flatten().map(|window| address(window.name)).collect()
}

/// Every page drawn from the set a fixture has: the window Song, each scene's, each track's, each clip's, each scale's,
/// each groove's and each draw's, each mixer's and each pattern's; then the windows of settings that they open.
pub fn live_addresses(document: &Document) -> Vec<PageAddress> {
    let song = document.song();
    let tracks = song.track_ids();
    let mut addresses = vec![PageAddress::SetFile];
    addresses.extend(song.scenes().iter().map(|scene| PageAddress::Scene { scene: scene.id() }));
    addresses.extend(tracks.iter().map(|&track| PageAddress::Track { track }));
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
    let mixers = SidebarMode::Mixers.rows(document.scope()).rows;
    let mixer = |row: ListedRow| PageAddress::Item { mode: SidebarMode::Mixers, name: row.name };
    addresses.extend(mixers.into_iter().map(mixer));
    let patterns = document.setlist().names_of(SetSectionWords::PATTERNS);
    addresses.extend(patterns.iter().map(|name| PageAddress::pattern(name)));
    let windows: Vec<PageAddress> =
        addresses.iter().flat_map(|page| window_addresses(page, document)).collect();
    addresses.extend(windows);
    addresses
}

/// The first page of each kind that a set has, each of the sidebar's modes' items' a kind of its own.
pub fn address_of_each_kind(document: &Document) -> Vec<PageAddress> {
    let kind = |address: &PageAddress| match address {
        PageAddress::Item { mode, .. } => format!("{mode:?}"),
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

/// The first submixer's page.
pub fn on_first_mixer() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    open_first_mixer(&mut reader);
    reader
}

/// Open the first submixer's page.
#[expect(clippy::expect_used, reason = "every set has a mixer")]
pub fn open_first_mixer(reader: &mut UiDescriptionReader) {
    reader.click_mode(PageName::MIXERS);
    let first = reader.sidebar_rows().first().cloned().expect("the sidebar lists the mixers");
    reader.click(&first, UiClickCount::Single);
}

/// The address of every page of the tests' set.
#[expect(clippy::expect_used, reason = "the tests' set opens")]
pub fn every_page_address() -> Vec<PageAddress> {
    live_addresses(&Document::open(Path::new(TEST_SET)).expect("the tests' set opens"))
}

/// The editor of the setting that the page edits as a row of steps, or of the one that the cursor is in among a page's
/// settings.
pub fn shown_editor(window: &UiWindow) -> Option<&'static OwnEditor> {
    window.page_address().edited_setting().or_else(|| window.own_editor())?.editor()
}

/// Open Arrange, or a page of the window's set over it, a window of settings over the page it belongs to, the keys on it.
pub fn open_page(window: &mut UiWindow, address: &PageAddress) {
    window.perform(UiUserInput::Action(UiChosenAction { action: Command::BackToArrange }));
    for page in [address.on_glass(), address.clone()] {
        let is_shown = *window.page_address() == page || window.open(page.clone());
        assert!(is_shown, "{page:?} opens");
    }
    window.perform(UiUserInput::Region(UiRegionClick { region: KeyRegion::Page }));
}

/// The generator of a kind of the clip on the tests' track in the tests' scene, in the tests' set.
#[expect(clippy::expect_used, reason = "the tests' set has the track and the scene")]
pub fn test_clip_generator(document: &Document, kind: &'static str) -> GeneratorAddress {
    let song = document.song();
    let track = track_named(song, TEST_TRACK).expect("the tests' track");
    let scene = scene_named(song, TEST_SCENE).and_then(|scene| song.scene_index(scene));
    let scene = scene.expect("the tests' scene");
    GeneratorAddress { holder: GeneratorOwner::Clip(ClipRef { scene, track }), kind }
}

/// A reader of the window on the tests' set, the tests' clip's page open on its generator of a kind, switched on.
pub fn reader_on_generator(kind: &'static str) -> UiDescriptionReader {
    reader_on_generator_of(test_window(), kind)
}

/// A reader of a window on the tests' set, the tests' clip's page open on its generator of a kind, switched on.
#[expect(clippy::expect_used, reason = "a test names a kind of generator there is")]
pub fn reader_on_generator_of(window: UiWindow, kind: &'static str) -> UiDescriptionReader {
    let layout = GeneratorSettings::of_kind(kind).and_then(|settings| settings.layout());
    let tabs = layout.expect("a kind of generator").tab_placements();
    let tab = tabs.first().expect("its tab").name.label();
    let mut reader = UiDescriptionReader::of(window);
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    reader.click(&tab, UiClickCount::Single);
    reader.turn_on_switches();
    reader
}

/// A tab of the page shown clicked, as a person's mouse clicks it: the page stays, drawn from the set on that tab.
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
