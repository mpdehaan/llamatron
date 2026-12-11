// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The system's menu bar, built from the window's description of it: llamatron's menus with their items and
//! shortcuts, the Window menu and Edit's Cut, Copy, Paste and Delete the system's own, the Help menu where the system
//! puts its search. Each of llamatron's items is named by its action, sent back to the window as an input when chosen,
//! and greyed afresh after every input.

use llamatron_ux::actions::edit::SystemItem;
use llamatron_ux::actions::{ActionId, MenuPlace, MenuShortcut, ShortcutKey};
use llamatron_ux::description::menu_bar::{
    MenuBarDescription, MenuDescription, MenuEntry, MenuItemDescription,
};
use llamatron_ux::window::input::{ChosenAction, UserInput};
use serde_json::Value;
use tauri::menu::{
    IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu, HELP_SUBMENU_ID,
    WINDOW_SUBMENU_ID,
};
use tauri::{AppHandle, Manager, Runtime};

use crate::commands::push;
use crate::session_thread::SessionThread;

/// The words of a shortcut as the menu reads them, joined by `+`.
const COMMAND: &str = "Cmd";
const SHIFT: &str = "Shift";
const JOINED: &str = "+";
/// A menu can always be opened; only its items are greyed.
const IS_MENU_ENABLED: bool = true;

/// Every item of the menu bar, by the action it does, to grey after an input.
pub(crate) struct MenuItems<R: Runtime> {
    items: Vec<(ActionId, MenuItem<R>)>,
}

/// The menu bar built from the window's description and set as the program's.
pub(crate) fn install_menu_bar<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let session = app.state::<SessionThread>();
    let description: MenuBarDescription = session
        .run(|window| window.menu_bar())
        .map_err(|_| tauri::Error::FailedToReceiveMessage)?;
    let mut items = Vec::new();
    let menus = description
        .menus
        .iter()
        .map(|menu| submenu(app, menu, &mut items))
        .collect::<tauri::Result<Vec<_>>>()?;
    let shown: Vec<&dyn IsMenuItem<R>> =
        menus.iter().map(|menu| -> &dyn IsMenuItem<R> { menu }).collect();
    app.set_menu(Menu::with_items(app, &shown)?)?;
    app.manage(MenuItems { items });
    Ok(())
}

/// A menu with its entries; the Window menu the system's own.
fn submenu<R: Runtime>(
    app: &AppHandle<R>,
    menu: &MenuDescription,
    items: &mut Vec<(ActionId, MenuItem<R>)>,
) -> tauri::Result<Submenu<R>> {
    let built = match menu.place {
        MenuPlace::Window => return window_menu(app, &menu.title),
        MenuPlace::Help => Submenu::with_id(app, HELP_SUBMENU_ID, &menu.title, IS_MENU_ENABLED)?,
        _ => Submenu::new(app, &menu.title, IS_MENU_ENABLED)?,
    };
    for entry in &menu.entries {
        match entry {
            MenuEntry::Item(item) => match SystemItem::of(item.action) {
                Some(system) => built.append(&system_item(app, system, &item.title)?)?,
                None => {
                    let made = own_item(app, item)?;
                    built.append(&made)?;
                    items.push((item.action, made));
                }
            },
            MenuEntry::Menu(under) => built.append(&submenu(app, under, items)?)?,
        }
    }
    Ok(built)
}

/// One of llamatron's own items, named by its action, with its shortcut.
fn own_item<R: Runtime>(
    app: &AppHandle<R>,
    item: &MenuItemDescription,
) -> tauri::Result<MenuItem<R>> {
    let shortcut = item.shortcut.map(accelerator);
    MenuItem::with_id(app, item_id(item.action), &item.title, !item.is_greyed, shortcut)
}

/// The system's own Edit item under its action's title, with the system's shortcut. The system greys it and sends it
/// to the web view, which acts on a text box's text; anywhere else the page passes it on to llamatron's action.
fn system_item<R: Runtime>(
    app: &AppHandle<R>,
    system: SystemItem,
    title: &str,
) -> tauri::Result<PredefinedMenuItem<R>> {
    let title = Some(title);
    match system {
        SystemItem::Cut => PredefinedMenuItem::cut(app, title),
        SystemItem::Copy => PredefinedMenuItem::copy(app, title),
        SystemItem::Paste => PredefinedMenuItem::paste(app, title),
        SystemItem::Delete => PredefinedMenuItem::delete(app, title),
    }
}

/// The system's Window menu, as Tauri's own menu bar has it.
fn window_menu<R: Runtime>(app: &AppHandle<R>, title: &str) -> tauri::Result<Submenu<R>> {
    Submenu::with_id_and_items(
        app,
        WINDOW_SUBMENU_ID,
        title,
        IS_MENU_ENABLED,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )
}

/// An item chosen, sent to the window as the action it names.
pub(crate) fn choose_menu_item<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    let named = serde_json::from_value::<ActionId>(Value::String(event.id().0.clone()));
    if let Ok(action) = named {
        push(app, UserInput::Action(ChosenAction { action }));
    }
}

/// Each item greyed or not as the window now says; nothing where the program has no menu bar, as in the tests.
pub(crate) fn grey_menu_items<R: Runtime>(app: &AppHandle<R>) {
    let Some(built) = app.try_state::<MenuItems<R>>() else {
        return;
    };
    let session = app.state::<SessionThread>();
    let Ok(description) = session.run(|window| window.menu_bar()) else {
        return;
    };
    for item in description.items() {
        let handle = built.items.iter().find(|(action, _)| *action == item.action);
        if let Some((_, handle)) = handle {
            let _ = handle.set_enabled(!item.is_greyed);
        }
    }
}

/// The item's name: its action's, as the window reads it back.
fn item_id(action: ActionId) -> String {
    let named = serde_json::to_value(action).ok();
    named.and_then(|name| name.as_str().map(str::to_string)).unwrap_or_default()
}

/// A shortcut in the words the menu reads.
fn accelerator(shortcut: MenuShortcut) -> String {
    let command = shortcut.is_command.then_some(COMMAND);
    let shift = shortcut.is_shifted.then_some(SHIFT);
    let words: Vec<&str> =
        [command, shift, Some(key_word(shortcut.key))].into_iter().flatten().collect();
    words.join(JOINED)
}

/// A shortcut's key in the words the menu reads.
fn key_word(key: ShortcutKey) -> &'static str {
    match key {
        ShortcutKey::C => "C",
        ShortcutKey::O => "O",
        ShortcutKey::Q => "Q",
        ShortcutKey::S => "S",
        ShortcutKey::V => "V",
        ShortcutKey::X => "X",
        ShortcutKey::Z => "Z",
        ShortcutKey::Slash => "Slash",
        ShortcutKey::F3 => "F3",
    }
}
