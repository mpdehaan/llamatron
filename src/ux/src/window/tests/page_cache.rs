// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page the window answers every key from is the page it would describe now, through each way a person changes
//! what a page shows: opening it, choosing its sides and tabs, a kit's voices among them, moving the cursor, changing
//! a value, undoing, playing and stopping.

use super::{choose, key};
use crate::actions::UiActionId;
use crate::testing::live_pages::every_page_window;
use crate::testing::test_window;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::{
    UiClickCount, UiModifiers, UiPointerButton, UiPointerPress, UiUserInput,
};
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

/// The keys a person moves about a page and changes a value with: the arrows, a value stepped up and down, and a
/// value cleared.
const KEYS: [&str; 7] =
    ["ArrowDown", "ArrowRight", "]", "ArrowDown", "[", "ArrowLeft", "Backspace"];

/// The places of the page shown: its sides and tabs, then every other.
fn places(window: &UiWindow) -> (Vec<UiCursorPlace>, Vec<UiCursorPlace>) {
    let places = window.describe_page().places().into_iter().map(|(_, place)| place);
    places.partition(|place| matches!(place, UiCursorPlace::Tab(_)))
}

/// Click a place of the page shown once, closing a picker or a dialog the click opens.
fn click(window: &mut UiWindow, place: &UiCursorPlace) {
    let Some(target) = UiTargetTable::of(window.describe_page().places()).target(place) else {
        return;
    };
    let button = UiPointerButton::Main;
    let modifiers = UiModifiers::default();
    let clicks = UiClickCount::Single;
    window.perform(UiUserInput::Pointer(UiPointerPress {
        target,
        button,
        clicks,
        modifiers,
        cell: None,
    }));
    if window.has_subwindow() {
        window.perform(key("Escape"));
    }
}

/// Each input a person makes on the page shown: each of its sides and tabs clicked in turn, each of a tab's places
/// clicked, a kit's voices among them, and on its first field the keys pressed, undone, played and stopped.
fn inputs_on_every_tab(window: &mut UiWindow, check: &mut impl FnMut(&UiWindow, String)) {
    let (sides, _) = places(window);
    for side in sides.iter().map(Some).chain(sides.is_empty().then_some(None)) {
        if let Some(side) = side {
            click(window, side);
        }
        let (tabs, _) = places(window);
        for tab in tabs.iter().map(Some).chain(tabs.is_empty().then_some(None)) {
            if let Some(tab) = tab {
                click(window, tab);
            }
            check(window, format!("choosing {side:?} {tab:?}"));
            inputs_on_every_place(window, &format!("{tab:?}"), check);
        }
    }
}

/// Each place of the page shown clicked, then on its first the keys pressed, undone, played and stopped.
fn inputs_on_every_place(
    window: &mut UiWindow,
    tab: &str,
    check: &mut impl FnMut(&UiWindow, String),
) {
    let (_, fields) = places(window);
    for field in &fields {
        click(window, field);
        check(window, format!("clicking {tab} {field:?}"));
    }
    let Some(first) = fields.first() else { return };
    click(window, first);
    let inputs = KEYS.into_iter().map(key);
    let actions = [UiActionId::Undo, UiActionId::Play, UiActionId::Stop].into_iter().map(choose);
    for (input, done) in inputs.chain(actions).zip(1..) {
        window.perform(input);
        check(window, format!("input {done} on {tab} {first:?}"));
    }
}

#[test]
fn the_page_every_key_is_answered_from_is_the_page_described_now_after_every_input() {
    let mut problems = Vec::new();
    let arrange = ("Arrange".to_string(), test_window());
    for (name, mut window) in std::iter::once(arrange).chain(every_page_window()) {
        let mut check = |window: &UiWindow, done: String| {
            if *window.describe_page() != window.build_page() {
                problems.push(format!("{name}: after {done}"));
            }
        };
        check(&window, "opening it".to_string());
        inputs_on_every_tab(&mut window, &mut check);
    }
    assert!(problems.is_empty(), "{problems:#?}");
}
