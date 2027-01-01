// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys the buttons under a page and under the sidebar's list name under the pointer: a button names its key only
//! where pressing the key does what a click on the button does.

use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::commands::keys::command_keys;
use llamatron_strings::text::legends::KeyName;
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ACTION_HINT};
use llamatron_strings::{fill, named};

use super::*;
use crate::testing::live_pages::address_of_each_kind;
use crate::testing::{click_sidebar_row, UiDescriptionReader};

/// A pattern and the scale of the tests' set.
mod test_names {
    pub(super) const PATTERN: &str = "bounce";
    pub(super) const SCALE: &str = "G Major";
}
use test_names::{PATTERN, SCALE};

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
    assert!(window.open(address.clone()), "{address:?} opens");
    match address {
        PageAddress::Item { mode, name } if SidebarMode::ALL.contains(mode) => {
            window.perform(choose(mode.command()));
            click_sidebar_row(&mut window, mode.list().label(name));
        }
        _ => {}
    }
    let mut reader = UiDescriptionReader::of(window);
    reader.send(UiUserInput::Region(UiRegionClick { region }));
    assert_eq!(reader.window().page_address(), address);
    reader
}

/// What a button says under the pointer.
fn hint(reader: &UiDescriptionReader, region: KeyRegion, command: Command) -> Option<String> {
    reader.button(region, command).map(|button| button.hint.clone())
}

/// Whether a button names a key.
fn names_own_key(button: &UiBarButton) -> bool {
    button.hint != crate::actions::title(button.action)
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
    let on_page = on_page_with_keys(&PageAddress::pattern(PATTERN), KeyRegion::Page);
    let of_page = hint(&on_page, KeyRegion::PageButtons, Command::Delete);
    assert_eq!(of_page, alone, "the key clears a note");
    let scale = PageAddress::Item { mode: SidebarMode::Scales, name: SCALE.to_string() };
    let on_list = on_page_with_keys(&scale, KeyRegion::List);
    let of_page = hint(&on_list, KeyRegion::PageButtons, Command::Delete);
    assert_eq!(of_page, alone, "the key is the row's");
    assert_eq!(hint(&on_list, KeyRegion::Foot, Command::Delete), Some(with_key));
}

/// On every kind of page, the keys on the page, in the sidebar's list and on the buttons under each: wherever
/// a button under either names its key, the key does what a click on the button does.
#[test]
fn a_key_a_button_names_does_what_a_click_on_the_button_does_on_every_kind_of_page() {
    let mut pressed = 0;
    for address in address_of_each_kind(&test_window().session.document) {
        for (region, keys_region) in button_and_key_regions() {
            let shown = on_page_with_keys(&address, keys_region);
            for button in shown.buttons(region).into_iter().filter(|button| names_own_key(button)) {
                let keys = command_keys(button.action);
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
