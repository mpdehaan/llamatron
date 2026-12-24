// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of one tab shows no row of tabs: a named generator's of every kind starts on its name, and an instrument's
//! row goes and comes back as its engine changes.

use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{MSG_BUILT_IN_SYNTH_ENGINE, MSG_MIDI_ENGINE, MSG_NAME_LABEL};
use llamatron_strings::text::window::ActionTitle;

use crate::testing::constants::{ENGINE_FIELD, TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::{
    added_generator_name, every_page_window, open_page, window_with_every_generator,
};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// Whether the legend at the page's foot names the keys that show the next tab.
fn has_next_tab_in_legend(reader: &UiDescriptionReader) -> bool {
    reader.legend_entries().iter().any(|(_, title)| *title == ActionTitle::NEXT_TAB)
}

/// No page of a set shows a row of one tab.
#[test]
fn no_page_shows_a_row_of_one_tab() {
    for (page, window) in every_page_window() {
        let titles = UiDescriptionReader::of(window).tab_titles();
        assert_ne!(titles.len(), 1, "{page}: {titles:?}");
    }
}

/// The page of a named generator of every kind opens with no row of tabs and the cursor on its name, from where Up goes
/// to the top bar; its legend has no key for the next tab, and Tab and Shift+Tab do nothing.
#[test]
fn a_named_generator_of_every_kind_has_no_row_of_tabs_and_starts_on_its_name() {
    for entry in GENERATOR_REGISTRY {
        let mut window = window_with_every_generator();
        let name = added_generator_name(entry.name);
        open_page(&mut window, &PageAddress::Item { mode: SidebarMode::Generators, name });
        let mut reader = UiDescriptionReader::of(window);
        assert_eq!(reader.tab_titles(), Vec::<String>::new(), "{}", entry.name);
        assert!(!has_next_tab_in_legend(&reader), "{}", entry.name);
        for key in [Key::Tab, Key::ShiftTab, Key::Up] {
            let cursor = reader.cursor_name();
            assert_eq!(cursor.as_deref(), Some(MSG_NAME_LABEL), "{} before {key:?}", entry.name);
            reader.press(key);
        }
        let region = reader.window().session.navigation.region();
        assert_eq!(region, KeyRegion::TopBar, "{}: Up from the page's top", entry.name);
    }
}

/// A clip's page has its row of tabs, one of them for every kind of generator a clip has of its own.
#[test]
fn a_clips_page_has_its_row_of_tabs() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double), "the clip opens");
    assert!(reader.tab_titles().len() > 1, "{:?}", reader.tab_titles());
    assert!(has_next_tab_in_legend(&reader));
}

/// An instrument on the MIDI engine has one tab, so no row of tabs; on the built-in synth it has its row. The cursor
/// stays on Engine as the row goes and as it comes back.
#[test]
fn an_instruments_row_of_tabs_goes_and_comes_back_with_its_engine_and_the_cursor_stays_on_engine() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    for (engine, has_row) in [(MSG_MIDI_ENGINE, false), (MSG_BUILT_IN_SYNTH_ENGINE, true)] {
        assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
        assert!(reader.click_subwindow_row(engine), "{engine} is offered");
        assert_eq!(!reader.tab_titles().is_empty(), has_row, "{engine}: {:?}", reader.tab_titles());
        assert_eq!(has_next_tab_in_legend(&reader), has_row, "{engine}");
        assert_eq!(reader.cursor_name().as_deref(), Some(ENGINE_FIELD), "{engine}");
        assert_eq!(reader.value(ENGINE_FIELD), Some(engine));
    }
}
