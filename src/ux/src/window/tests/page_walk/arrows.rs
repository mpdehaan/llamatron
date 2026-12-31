// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrows on the tab shown: held down from where the tab opens, they reach every place of it, and after each the
//! page the window answers keys from is the page as it is now.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::KeyRegion;

use crate::description::details::UiDetailsDescription;
use crate::testing::held_stroke;
use crate::testing::live_pages::details;
use crate::window::input::UiUserInput;
use crate::window::UiWindow;

/// The arrows, in the order they are pressed from each place; the place the last leads to is the first gone on from.
const ARROWS: [Key; 4] = [Key::Left, Key::Up, Key::Right, Key::Down];

/// The buttons at the right of the tabs that no arrow goes to from the tab shown, since Right shows the tab beside it: all
/// but from the last tab. The buttons over the tabs are reached from every tab.
fn buttons_past_other_tabs(page: &UiDetailsDescription) -> Vec<Focus> {
    if page.has_buttons_above() || page.tabs.labels.last().is_none_or(|tab| tab.is_chosen) {
        return Vec::new();
    }
    page.tab_row_buttons.iter().map(|placed| placed.place().1).collect()
}

/// The places of the tab shown that the arrows go to: all but the names of the other tabs, the buttons past them, the type
/// of a part on its tile and the name of a group of settings, which a click chooses, and a place only a drag lands on.
fn places_to_reach(window: &UiWindow) -> Vec<Focus> {
    let page = details(window);
    let tab_shown = page.as_ref().and_then(|page| page.chosen_tab().and_then(|tab| tab.name));
    let is_type = |id: &FieldId| page.as_ref().is_some_and(|page| page.tab_of_type(id).is_some());
    let past_tabs = page.as_ref().map(buttons_past_other_tabs).unwrap_or_default();
    let is_reached = |place: &Focus| match place {
        _ if past_tabs.contains(place) => false,
        Focus::Field(id) => !is_type(id),
        Focus::Tab(name) => Some(*name) == tab_shown,
        Focus::SettingsGroup(_) => false,
        _ => !place.is_drop_only(),
    };
    let places = window.describe_page().places().into_iter().map(|(_, place)| place);
    places.filter(is_reached).collect()
}

/// Where the person is on the page shown.
fn visit(window: &UiWindow) -> PageVisit {
    window.session.navigation.trail().top().clone()
}

/// Put the page shown back as a visit of it was, the keys on the page.
fn return_to(window: &mut UiWindow, visit: PageVisit) {
    window.session.navigation.give_keys(KeyRegion::Page);
    *window.session.navigation.trail_mut().top_mut() = visit;
}

/// An arrow held down until the cursor is on another place or goes no further, as through the lines of a drawing.
fn hold(window: &mut UiWindow, arrow: Key) {
    let from = visit(window);
    let mut before = None;
    while before.as_ref() != Some(&visit(window)) && visit(window).cursor == from.cursor {
        before = Some(visit(window));
        window.perform(UiUserInput::Key(held_stroke(arrow)));
    }
}

/// What is wrong with the arrows on the tab shown, the cursor then back where it was. From each place reached the four
/// arrows are pressed in turn, the last place reached first, until no place is left to reach.
pub(super) fn faults(window: &mut UiWindow) -> Vec<String> {
    let mut unreached = places_to_reach(window);
    let start = visit(window);
    unreached.retain(|place| start.cursor.as_ref() != Some(place));
    let mut reached = vec![start.clone()];
    let mut faults = Vec::new();
    while let Some(from) = reached.pop().filter(|_| !unreached.is_empty()) {
        for arrow in ARROWS {
            return_to(window, from.clone());
            hold(window, arrow);
            let shown = window.describe_page();
            if *shown != window.build_placed_page(&window.shown_visit()) {
                let place = &from.cursor;
                faults.push(format!("{arrow:?} from {place:?} leaves the page as it was before"));
            }
            let cursor = shown.cursor_place();
            if let Some(Focus::SettingsGroup(name)) = &cursor {
                faults.push(format!("{arrow:?} from {:?} stops on the name {name:?}", from.cursor));
            }
            if let Some(at) = unreached.iter().position(|place| Some(place) == cursor.as_ref()) {
                unreached.swap_remove(at);
                reached.push(visit(window));
            }
        }
    }
    return_to(window, start);
    faults.extend(unreached.into_iter().map(|place| format!("no arrow reaches {place:?}")));
    faults
}
