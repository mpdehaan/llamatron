// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys list, Help's Keyboard Navigation tab: every key that acts where the person is, from the one table of
//! actions, each its keys as the key table names them beside its action's title, in columns on one text screen: GLOBAL,
//! two columns of the window's own keys, which work everywhere (3105); and THIS SCREEN, two columns of the keys of the
//! page shown, ESC and Space or ENTER among them for what they do there (the user, 2026-12-14).

use llamatron_model::commands::availability::CommandScope;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::naming::name_order;
use llamatron_session::commands::dispatcher::{CommandDispatcher, KeyScope};
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::text::window::{
    MSG_WINDOW_KEYS_EDIT, MSG_WINDOW_KEYS_GLOBAL, MSG_WINDOW_KEYS_OPEN, MSG_WINDOW_KEYS_THIS_SCREEN,
};

use crate::actions::{is_built, shown_keys, title};
use crate::description::list::UiListDescription;
use crate::window::targets::UiTargetRange;
use crate::window::UiWindow;

/// The keys whose act depends on the screen, wherever their action is declared.
const SCREENS_KEYS: [Key; 3] = [Key::Escape, Key::Space, Key::Enter];
/// The columns GLOBAL's keys stand in, and THIS SCREEN's.
pub const COLUMNS_A_HEADING: usize = 2;
/// The cells a key takes in a column: its keys and its title.
pub const CELLS_A_KEY: usize = 2;
/// The list's columns of keys: GLOBAL's two and THIS SCREEN's two.
pub const KEY_COLUMNS: usize = 2 * COLUMNS_A_HEADING;

/// A key's row of the list: its keys and its title.
type UiKeyCells = [String; CELLS_A_KEY];

/// The keys list for the screen shown: GLOBAL's keys and THIS SCREEN's, each sorted by title and split evenly between
/// two columns; a key two actions share listed once, titled by what it does where the cursor is (1508 A), ENTER by the
/// page's or the sidebar's own act where no action acts on it there; each column a key's keys and its title, a line at
/// its left, a column's heading reaching over its titles where it is the wider.
pub fn keys_list(window: &UiWindow) -> UiListDescription {
    let dispatcher = window.dispatcher();
    let (screen, global): (Vec<Command>, Vec<Command>) = dispatcher
        .screens_keys(is_built)
        .into_iter()
        .filter(|command| shown_keys(dispatcher.keys(*command)).is_some())
        .partition(|command| is_screens(*command));
    let cells = |commands: &[Command]| -> Vec<UiKeyCells> {
        let cell = |command: &Command| {
            let keys = shown_keys(dispatcher.keys(*command)).unwrap_or_default();
            [keys, title(*command).to_string()]
        };
        commands.iter().map(cell).collect()
    };
    let enter = enter_title(window, &dispatcher);
    let screen: Vec<Command> =
        screen.into_iter().filter(|command| enter.is_none() || !is_entered(*command)).collect();
    let mut screen = cells(&screen);
    if let Some(title) = enter {
        screen.push([Key::Enter.shown().unwrap_or_default(), title.to_string()]);
    }
    let mut columns = sorted_columns(cells(&global));
    columns.extend(sorted_columns(screen));
    let lines = columns.iter().map(Vec::len).max().unwrap_or_default();
    let rows = (0..lines).map(|line| {
        let at = |column: &Vec<UiKeyCells>| column.get(line).cloned().unwrap_or_default();
        columns.iter().flat_map(at).collect()
    });
    let mut list = UiListDescription::of_rows(rows.collect(), UiTargetRange::KeysList.first());
    for (at, title) in headings().into_iter().enumerate() {
        let width = u32::try_from(title.chars().count()).unwrap_or(u32::MAX);
        let keys = list.headings.get(at).map_or(0, |heading| heading.cells);
        if let Some(titles) = list.headings.get_mut(at + 1) {
            titles.cells = titles.cells.max(width.saturating_sub(keys + 1));
        }
        if let Some(heading) = list.headings.get_mut(at) {
            heading.title = title.to_string();
            heading.is_ruled = at % CELLS_A_KEY == 0;
        }
    }
    list
}

/// A heading's keys sorted by their titles as names sort, ignoring case, and split evenly between its columns, the first
/// holding the one more where they are odd (3099).
fn sorted_columns(mut keys: Vec<UiKeyCells>) -> Vec<Vec<UiKeyCells>> {
    keys.sort_by_cached_key(|[_, title]| name_order(title));
    let half = keys.len().div_ceil(COLUMNS_A_HEADING);
    let second = keys.split_off(half);
    vec![keys, second]
}

/// What ENTER does where the page or the sidebar takes it, no action acting on it there: opens what the cursor is on,
/// on Arrange or in the sidebar, or edits the cursor's field on another page; none where an action takes it.
fn enter_title(window: &UiWindow, dispatcher: &CommandDispatcher) -> Option<&'static str> {
    if dispatcher.taking_keys().into_iter().any(is_entered) {
        return None;
    }
    match dispatcher.keys_in() {
        KeyScope::SidebarList => Some(MSG_WINDOW_KEYS_OPEN),
        KeyScope::Page if *window.page_address() == PageAddress::Arrange => {
            Some(MSG_WINDOW_KEYS_OPEN)
        }
        KeyScope::Page => Some(MSG_WINDOW_KEYS_EDIT),
        _ => None,
    }
}

/// The columns' headings, a key's two cells each: GLOBAL over its first column's keys, THIS SCREEN over its first
/// column's keys, none over the rest.
fn headings() -> [&'static str; KEY_COLUMNS * CELLS_A_KEY] {
    [MSG_WINDOW_KEYS_GLOBAL, "", "", "", MSG_WINDOW_KEYS_THIS_SCREEN, "", "", ""]
}

/// Whether a command's keys act for the screen shown: one of a page's own, or one pressed with ESC, Space or ENTER,
/// whose act depends on the screen.
fn is_screens(command: Command) -> bool {
    let is_everywhere = command.scope() == Some(CommandScope::Everywhere);
    !is_everywhere || command_keys(command).keys.iter().any(|key| SCREENS_KEYS.contains(key))
}

/// Whether ENTER presses a command.
fn is_entered(command: Command) -> bool {
    command_keys(command).keys.contains(&Key::Enter)
}
