// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every kind of page opened, on the tests' set and on each fixture, each with a named generator of every kind, and each
//! of its tabs clicked: every tab of a kind of page not met before shows as it must, the arrows reach every place of it,
//! `[` and `]` step each of its gauges there and back, and looking at it edits nothing. A test a kind of object, which
//! nextest runs side by side.

mod arrows;
mod gauges;
mod list_orders;
mod one_tab;
mod part_types;
mod shown;

use std::collections::BTreeSet;
use std::path::Path;

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::testing::fixtures::{arena_rock, FIXTURES};
use llamatron_document::Document;
use llamatron_model::addresses::PatternRef;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_song_writing::choices::WizardChoices;

use crate::description::details::UiFieldDescription;
use crate::testing::constants::{TEST_SET, WIZARD_SEED};
use crate::testing::live_pages::{live_addresses, open_page, with_every_generator};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::new_song_address;
use crate::window::UiWindow;

/// The kinds of page the walk is split by, a test each: a track's and a clip's by the kind of track.
#[derive(Clone, Copy, Debug, PartialEq)]
enum UiWalkedKind {
    Arrange,
    SetFile,
    Scene,
    Track(TrackType),
    Clip(TrackType),
    Item(SidebarMode),
    NewSong,
}

impl UiWalkedKind {
    fn of(address: &PageAddress, song: &Song) -> Option<UiWalkedKind> {
        match address {
            PageAddress::Arrange => Some(UiWalkedKind::Arrange),
            PageAddress::SetFile => Some(UiWalkedKind::SetFile),
            PageAddress::Scene { .. } => Some(UiWalkedKind::Scene),
            PageAddress::Track { track, .. } => Some(UiWalkedKind::Track(song.track_type(*track))),
            PageAddress::Clip { track, .. } => Some(UiWalkedKind::Clip(song.track_type(*track))),
            PageAddress::Item { mode, .. } => Some(UiWalkedKind::Item(*mode)),
            PageAddress::Pending(_) => Some(UiWalkedKind::NewSong),
            PageAddress::OwnEditor(_) | PageAddress::StressTable => None,
        }
    }

    /// The addresses of the pages of the kind on a set.
    fn addresses(self, document: &Document) -> Vec<PageAddress> {
        let new_song = new_song_address(WizardChoices::new(arena_rock(), WIZARD_SEED));
        let every = [PageAddress::Arrange, new_song].into_iter().chain(live_addresses(document));
        every.filter(|address| UiWalkedKind::of(address, document.song()) == Some(self)).collect()
    }
}

/// The sets walked, each by its name: the tests' set, then each fixture, a named generator of every kind added to each
/// and nothing of it to undo.
fn walked_sets() -> impl Iterator<Item = (&'static str, Document)> {
    let test_set = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let fixtures = FIXTURES.iter().map(|fixture| (fixture.name, (fixture.build)()));
    let sets = std::iter::once((TEST_SET, test_set)).chain(fixtures);
    sets.map(|(name, document)| {
        (name, Document::new(with_every_generator(document).setlist().clone(), None))
    })
}

/// What a tab of a kind of page is, by what it shows: its tabs, the tab chosen, and its fields' places and controls, so
/// that two tracks of the same kind are walked once and a generator of each kind apart.
fn signature(reader: &UiDescriptionReader) -> String {
    let Some(page) = reader.details() else { return String::new() };
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let fields = columns.flat_map(|column| {
        let fields = column.fields.iter().flat_map(UiFieldDescription::on_line);
        fields.map(|field| {
            let control = std::mem::discriminant(&field.control);
            format!("{:?} {} {control:?}", column.heading, field.label)
        })
    });
    let fields: Vec<String> = fields.collect();
    let drawn =
        (page.list().is_some(), page.grid.is_some(), page.table.is_some(), page.sections.len());
    format!("{:?} {:?} {fields:?} {drawn:?}", reader.tab_titles(), reader.chosen_tab())
}

/// What is wrong with the tab shown, each gauge tried only where no tab met before shows it.
fn tab_faults(reader: &mut UiDescriptionReader, met: &mut BTreeSet<String>) -> Vec<String> {
    let mut faults = shown::faults(reader);
    faults.extend(gauges::faults(reader, met));
    faults.extend(reader.change_window(arrows::faults));
    faults
}

/// What is wrong with a page just opened, on each of its tabs that shows what no tab met before shows, and with the set
/// where looking at them edits it.
fn page_faults(reader: &mut UiDescriptionReader, met: &mut BTreeSet<String>) -> Vec<String> {
    let steps = reader.window().session.document.undo_step_count();
    let mut faults = pattern_tab_faults(reader);
    faults.extend(one_tab::faults(reader));
    let titles = reader.tab_titles();
    for title in titles.iter().map(Some).chain(titles.is_empty().then_some(None)) {
        let is_shown = title.is_none_or(|title| reader.click(title, UiClickCount::Single));
        assert!(is_shown, "a click shows the tab {title:?}");
        if met.insert(signature(reader)) {
            let of_tab = tab_faults(reader, met);
            faults.extend(of_tab.into_iter().map(|fault| format!("on {title:?}, {fault}")));
        }
    }
    let document = &reader.window().session.document;
    if document.undo_step_count() != steps || document.is_dirty() {
        faults.push("looking at the page edits the set".to_string());
    }
    faults
}

/// A pattern's page shows the tabs of its kind, opens on the first of them, and Tab shows each in turn, round to that
/// one again: each tab the pattern is drawn on drawing it with the cursor in the drawing, as a click on the tab puts it
/// too, and each tab of its settings (Details, Fades) showing its fields.
fn pattern_tab_faults(reader: &mut UiDescriptionReader) -> Vec<String> {
    let address = reader.window().page_address().clone();
    let PageAddress::Item { mode: SidebarMode::Patterns, name } = address else {
        return Vec::new();
    };
    let object = PageObject::Pattern(PatternRef { name });
    let tabs = Page::of(&object).tabs(&object, reader.window().session.document.scope());
    let expected: Vec<TabName> = tabs.iter().map(|tab| tab.name).collect();
    let titles: Vec<String> = expected.iter().map(TabName::label).collect();
    let first = titles.first().map(String::as_str);
    if reader.tab_titles() != titles || reader.chosen_tab() != first {
        let chosen = reader.chosen_tab();
        return vec![format!("the tabs are {:?} on {chosen:?}", reader.tab_titles())];
    }
    let in_turn = expected.into_iter().cycle().skip(1).take(titles.len());
    in_turn.filter_map(|name| next_tab_fault(reader, name)).collect()
}

/// What is wrong with a pattern's tab that Tab shows next, and then a click on it.
fn next_tab_fault(reader: &mut UiDescriptionReader, name: TabName) -> Option<String> {
    reader.press(Key::Tab);
    let title = name.label();
    let is_drawing = is_pattern_drawing(name);
    let page = reader.details()?;
    let is_drawn = page.grid.is_some() || !page.sections.is_empty();
    let is_shown = if is_drawing { is_drawn } else { !page.groups.is_empty() };
    if reader.chosen_tab() != Some(&title) || !is_shown {
        return Some(format!("Tab shows {:?}, drawn {is_drawn}, not {title}", reader.chosen_tab()));
    }
    let on_key = reader.cursor();
    reader.click(&title, UiClickCount::Single);
    let is_astray =
        |cursor: &Option<Focus>| is_drawing && matches!(cursor, None | Some(Focus::Tab(_)));
    let astray = [on_key, reader.cursor()].into_iter().find(is_astray)?;
    Some(format!("Tab to {title}, or a click on it, puts the cursor on {astray:?}"))
}

/// Walk every page of a kind on every set walked, failing with every fault met.
fn assert_walked(kind: UiWalkedKind) {
    let (mut met, mut faults) = (BTreeSet::new(), Vec::new());
    for (set, document) in walked_sets() {
        let addresses = kind.addresses(&document);
        let mut window = UiWindow::new(SetSession::new(document));
        for address in addresses {
            open_page(&mut window, &address);
            let mut reader = UiDescriptionReader::of(window);
            let of_page = page_faults(&mut reader, &mut met);
            faults.extend(of_page.into_iter().map(|fault| format!("{set} {address:?}: {fault}")));
            window = reader.into_window();
        }
    }
    assert!(!met.is_empty(), "no set has a page of the kind {kind:?}");
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn every_kind_of_arrange_is_walked() {
    assert_walked(UiWalkedKind::Arrange);
}

#[test]
fn every_kind_of_set_page_is_walked() {
    assert_walked(UiWalkedKind::SetFile);
}

#[test]
fn every_kind_of_scene_page_is_walked() {
    assert_walked(UiWalkedKind::Scene);
}

#[test]
fn every_kind_of_melodic_tracks_page_is_walked() {
    assert_walked(UiWalkedKind::Track(TrackType::Normal));
}

#[test]
fn every_kind_of_drum_tracks_page_is_walked() {
    assert_walked(UiWalkedKind::Track(TrackType::Drum));
}

#[test]
fn every_kind_of_kit_tracks_page_is_walked() {
    assert_walked(UiWalkedKind::Track(TrackType::Kit));
}

#[test]
fn every_kind_of_melodic_clips_page_is_walked() {
    assert_walked(UiWalkedKind::Clip(TrackType::Normal));
}

#[test]
fn every_kind_of_drum_clips_page_is_walked() {
    assert_walked(UiWalkedKind::Clip(TrackType::Drum));
}

#[test]
fn every_kind_of_kit_clips_page_is_walked() {
    assert_walked(UiWalkedKind::Clip(TrackType::Kit));
}

#[test]
fn every_kind_of_scale_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Scales));
}

#[test]
fn every_kind_of_groove_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Grooves));
}

#[test]
fn every_kind_of_draw_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Draws));
}

#[test]
fn every_kind_of_mixers_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Mixers));
}

#[test]
fn every_kind_of_generator_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Generators));
}

#[test]
fn every_kind_of_pattern_page_is_walked() {
    assert_walked(UiWalkedKind::Item(SidebarMode::Patterns));
}

#[test]
fn every_kind_of_new_songs_page_is_walked() {
    assert_walked(UiWalkedKind::NewSong);
}
