// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys the buttons under a page and under the sidebar's list name under the pointer: a button names its key only
//! where pressing the key does what a click on the button does.

use llamatron_model::commands::bars::SET_PAGE_BUTTONS;
use llamatron_strings::text::legends::KeyName;
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ACTION_HINT};
use llamatron_strings::{fill, named};

use super::*;
use crate::testing::live_pages::live_addresses;
use crate::testing::{click_sidebar_row, UiDescriptionReader};

/// The regions of buttons under the page and under the sidebar's list.
const BUTTON_REGIONS: [KeyRegion; 2] = [KeyRegion::PageButtons, KeyRegion::Foot];
/// The regions the keys are given to: the page, the list, and the buttons under each.
const KEY_REGIONS: [KeyRegion; 4] =
    [KeyRegion::Page, KeyRegion::List, KeyRegion::PageButtons, KeyRegion::Foot];

/// Each region of buttons with each region the keys are given to.
fn button_and_key_regions() -> impl Iterator<Item = (KeyRegion, KeyRegion)> {
    BUTTON_REGIONS.iter().flat_map(|region| KEY_REGIONS.map(|keys| (*region, keys)))
}

/// The tests' set with a page open, a listed item's from its row in the sidebar's list, and the keys given to a region.
fn on_page_with_keys(address: &PageAddress, region: KeyRegion) -> UiDescriptionReader {
    let mut window = test_window();
    window.session.playback.use_test_clock(&TestClock::default());
    if let PageAddress::Item { mode, name } = address {
        assert!(window.open(PageAddress::Item { mode: *mode, name: name.clone() }));
        window.perform(choose(mode.command().expect("each mode is chosen by a command")));
        click_sidebar_row(&mut window, name);
    } else {
        assert!(window.open(address.clone()), "{address:?} opens");
    }
    let mut reader = UiDescriptionReader::of(window);
    reader.send(UiUserInput::Region(UiRegionClick { region }));
    assert_eq!(reader.window().page_address(), address);
    reader
}

/// The first page of each kind the tests' set has: the set's, a scene's, each side of a track's, a clip's and a listed
/// item's in each of the sidebar's modes.
fn each_kind_of_page() -> Vec<PageAddress> {
    let is_same_kind = |one: &PageAddress, other: &PageAddress| match (one, other) {
        (PageAddress::Track { half, .. }, PageAddress::Track { half: other, .. }) => half == other,
        (PageAddress::Item { mode, .. }, PageAddress::Item { mode: other, .. }) => mode == other,
        _ => std::mem::discriminant(one) == std::mem::discriminant(other),
    };
    let mut kinds: Vec<PageAddress> = Vec::new();
    for address in live_addresses(&test_window().session.document) {
        if !kinds.iter().any(|kind| is_same_kind(kind, &address)) {
            kinds.push(address);
        }
    }
    kinds
}

/// What a button says under the pointer.
fn hint(reader: &UiDescriptionReader, region: KeyRegion, command: Command) -> Option<String> {
    reader.button(region, command).map(|button| button.hint.clone())
}

/// Whether a button names a key, leaving out the set page's own, which ask the system for a file.
fn names_own_key(button: &UiBarButton) -> bool {
    let is_set_page_button = SET_PAGE_BUTTONS.commands().any(|command| command == button.action);
    !is_set_page_button && button.hint != crate::actions::title(button.action)
}

/// What a person sees and hears after an act: the page, the dialog open, whether something plays and the sidebar's
/// list, which shows what was added, copied or deleted.
fn outcome(reader: &UiDescriptionReader) -> impl PartialEq + std::fmt::Debug {
    let window = reader.window();
    let dialog = subwindow_kind(&window.subwindow());
    (window.page_address().clone(), dialog, window.is_playing(), reader.sidebar_rows())
}

#[test]
fn delete_names_backspace_under_the_list_with_the_keys_there_and_never_under_a_patterns_page() {
    let with_key = named(
        MSG_WINDOW_ACTION_HINT,
        &[(fill::ACTION, ActionTitle::DELETE.into()), (fill::KEY, KeyName::BACKSPACE.into())],
    );
    let alone = Some(ActionTitle::DELETE.to_string());
    let pattern = "bounce";
    let address = PageAddress::pattern(pattern);
    let on_page = on_page_with_keys(&address, KeyRegion::Page);
    assert_eq!(hint(&on_page, KeyRegion::PageButtons, Command::Delete), alone);
    assert_eq!(hint(&on_page, KeyRegion::Foot, Command::Delete), alone, "it clears a note");
    let on_list = on_page_with_keys(&address, KeyRegion::List);
    assert_eq!(hint(&on_list, KeyRegion::PageButtons, Command::Delete), alone, "the row's");
    assert_eq!(hint(&on_list, KeyRegion::Foot, Command::Delete), Some(with_key));
}

/// On every kind of page, the keys on the page, in the sidebar's list and on the buttons under each: wherever
/// a button under either names its key, the key does what a click on the button does.
#[test]
fn a_key_a_button_names_does_what_a_click_on_the_button_does_on_every_kind_of_page() {
    let mut pressed = 0;
    for address in each_kind_of_page() {
        for (region, keys_region) in button_and_key_regions() {
            let shown = on_page_with_keys(&address, keys_region);
            for button in shown.buttons(region).into_iter().filter(|button| names_own_key(button)) {
                let keys = shown.window().dispatcher().keys(button.action);
                let mut by_key = on_page_with_keys(&address, keys_region);
                by_key.press(*keys.first().expect("a button whose hint names a key has one"));
                let mut clicked = on_page_with_keys(&address, keys_region);
                clicked.click_button(region, button.action);
                assert_eq!(outcome(&by_key), outcome(&clicked), "{address:?}: {}", button.hint);
                pressed += 1;
            }
        }
    }
    assert!(pressed > 0, "some button names its key");
}
