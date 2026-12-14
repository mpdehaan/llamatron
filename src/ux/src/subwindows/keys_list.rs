// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys list, Help's Keyboard Navigation tab: every key that acts where the person is, from the one table of
//! actions, each its keys as the tracker shows them beside its action's title, in columns on one text screen: GLOBAL,
//! the window's own keys, which work everywhere; and THIS SCREEN, two columns of its own, the keys of the page shown,
//! ESC and Space or ENTER among them for what they do there (the user, 2026-12-14).

use llamatron_strings::text::window::{
    MSG_WINDOW_KEYS_EDIT, MSG_WINDOW_KEYS_GLOBAL, MSG_WINDOW_KEYS_OPEN, MSG_WINDOW_KEYS_THIS_SCREEN,
};

use crate::actions::{screens_keys, taking_keys, UiActionOwner, UiActionScope, UiUserAction};
use crate::description::list::UiListDescription;
use crate::keys::chords::UiKeyChord;
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

/// The first of the keys list's targets, past every page's.
const FIRST_TARGET: u32 = 7000;
/// The keys whose act depends on the screen, wherever their action is declared.
const SCREENS_KEYS: [UiKeyChord; 3] = [UiKeyChord::ESCAPE, UiKeyChord::SPACE, UiKeyChord::ENTER];
/// The columns THIS SCREEN's keys stand in.
const SCREEN_COLUMNS: usize = 2;
/// The cells a key takes in a column: its keys and its title.
pub const CELLS_A_KEY: usize = 2;
/// The list's columns of keys: GLOBAL's and THIS SCREEN's.
pub const KEY_COLUMNS: usize = 1 + SCREEN_COLUMNS;

/// A key's row of the list: its keys and its title.
type UiKeyCells = [String; CELLS_A_KEY];

/// The keys list for the screen shown: GLOBAL's keys in its column, THIS SCREEN's split evenly between its two, the first
/// holding the one more where they are odd; a key two actions share listed once, titled by what it does where the
/// cursor is (1508 A), ENTER by the page's or the sidebar's own act where no action acts on it there; each column a
/// key's keys and its title, a column's heading reaching over its titles where it is the wider.
pub fn keys_list(window: &UiWindow) -> UiListDescription {
    let (screen, global): (Vec<&UiUserAction>, Vec<&UiUserAction>) = screens_keys(window)
        .into_iter()
        .filter(|action| action.shown_keys().is_some())
        .partition(is_screens);
    let cells = |actions: &[&UiUserAction]| -> Vec<UiKeyCells> {
        let cell = |action: &&UiUserAction| {
            [action.shown_keys().unwrap_or_default(), action.title.to_string()]
        };
        actions.iter().map(cell).collect()
    };
    let enter = enter_title(window);
    let is_enter = |action: &&&UiUserAction| action.keys.contains(&UiKeyChord::ENTER);
    let screen: Vec<&UiUserAction> =
        screen.iter().filter(|action| enter.is_none() || !is_enter(action)).copied().collect();
    let mut screen = cells(&screen);
    if let Some(title) = enter {
        screen.push([UiKeyChord::ENTER.shown.to_string(), title.to_string()]);
    }
    let half = screen.len().div_ceil(SCREEN_COLUMNS);
    let columns = [cells(&global), screen[..half].to_vec(), screen[half..].to_vec()];
    let lines = columns.iter().map(Vec::len).max().unwrap_or_default();
    let rows = (0..lines).map(|line| {
        let at = |column: &Vec<UiKeyCells>| column.get(line).cloned().unwrap_or_default();
        columns.iter().flat_map(at).collect()
    });
    let mut list = UiListDescription::of_rows(rows.collect(), FIRST_TARGET);
    for (at, title) in headings().into_iter().enumerate() {
        let width = u32::try_from(title.chars().count()).unwrap_or(u32::MAX);
        let keys = list.headings.get(at).map_or(0, |heading| heading.cells);
        if let Some(titles) = list.headings.get_mut(at + 1) {
            titles.cells = titles.cells.max(width.saturating_sub(keys + 1));
        }
        if let Some(heading) = list.headings.get_mut(at) {
            heading.title = title.to_string();
        }
    }
    list
}

/// What ENTER does where the page or the sidebar takes it, no action acting on it there: opens what the cursor is on,
/// on Arrange or in the sidebar, or edits the cursor's field on another page; none where an action takes it.
fn enter_title(window: &UiWindow) -> Option<&'static str> {
    if taking_keys(window).any(|action| action.keys.contains(&UiKeyChord::ENTER)) {
        return None;
    }
    match window.key_scope() {
        UiActionScope::Sidebar => Some(MSG_WINDOW_KEYS_OPEN),
        UiActionScope::Page if *window.page_address() == UiPageAddress::Arrange => {
            Some(MSG_WINDOW_KEYS_OPEN)
        }
        UiActionScope::Page => Some(MSG_WINDOW_KEYS_EDIT),
        _ => None,
    }
}

/// The columns' headings, a key's two cells each: GLOBAL over its keys, THIS SCREEN over its first column's keys, none
/// over the rest.
fn headings() -> [&'static str; KEY_COLUMNS * CELLS_A_KEY] {
    [MSG_WINDOW_KEYS_GLOBAL, "", MSG_WINDOW_KEYS_THIS_SCREEN, "", "", ""]
}

/// Whether an action's keys act for the screen shown: one of a page's own, or one pressed with ESC, Space or ENTER, whose
/// act depends on the screen.
fn is_screens(action: &&UiUserAction) -> bool {
    let is_windows = UiActionOwner::Window.actions().iter().any(|own| own.id == action.id);
    !is_windows || action.keys.iter().any(|key| SCREENS_KEYS.contains(key))
}
