// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The system's menu bar, built from the window's menu tree: llamatron's menus with their items and shortcuts, the
//! Window menu and Edit's Cut, Copy, Paste and Delete the system's own, the Help menu where the system puts its search.
//! Each of llamatron's items is named by its command, sent back to the window as an input when chosen, and greyed
//! afresh after every input by its command's standing.

use std::sync::Mutex;

use llamatron_ux::description::menu_bar::{
    Menu, MenuEntry, MenuKind, SystemMenuItem, UiMenuItem, UiShortcut, MENU_BAR,
};
use tauri::menu::{
    IsMenuItem, Menu as SystemMenu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
    HELP_SUBMENU_ID, WINDOW_SUBMENU_ID,
};
use tauri::{AppHandle, Manager, Runtime};

use crate::commands::push;
use crate::session_thread::UiSessionThread;

/// The words of a shortcut as the menu reads them, joined by `+`, and the one key whose word is not its own name
/// upper-cased.
const COMMAND: &str = "Cmd";
const SHIFT: &str = "Shift";
const JOINED: &str = "+";
const SLASH: (char, &str) = ('/', "Slash");
/// A menu can always be opened; only its items are greyed.
const IS_MENU_ENABLED: bool = true;

/// Every item of the menu bar, as the window describes it, to grey after an input and to send back when chosen, and
/// whether each is enabled as last set, so that only an item whose state changed is set again.
pub(crate) struct UiMenuItems<R: Runtime> {
    items: Vec<(UiMenuItem, MenuItem<R>)>,
    enabled: Mutex<Vec<bool>>,
}

/// The menu bar built from the window's menu tree and set as the program's, each item greyed as the window stands.
pub(crate) fn install_menu_bar<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let mut items = Vec::new();
    let menus = MENU_BAR
        .iter()
        .map(|menu| submenu(app, menu, &mut items))
        .collect::<tauri::Result<Vec<_>>>()?;
    let shown: Vec<&dyn IsMenuItem<R>> =
        menus.iter().map(|menu| -> &dyn IsMenuItem<R> { menu }).collect();
    app.set_menu(SystemMenu::with_items(app, &shown)?)?;
    let enabled = Mutex::new(vec![IS_MENU_ENABLED; items.len()]);
    app.manage(UiMenuItems { items, enabled });
    grey_menu_items(app);
    Ok(())
}

/// A menu with its entries; the Window menu the system's own.
fn submenu<R: Runtime>(
    app: &AppHandle<R>,
    menu: &Menu,
    items: &mut Vec<(UiMenuItem, MenuItem<R>)>,
) -> tauri::Result<Submenu<R>> {
    let built = match menu.kind {
        MenuKind::SystemWindow => return window_menu(app, menu.title),
        MenuKind::SystemHelp => {
            Submenu::with_id(app, HELP_SUBMENU_ID, menu.title, IS_MENU_ENABLED)?
        }
        MenuKind::Own => Submenu::new(app, menu.title, IS_MENU_ENABLED)?,
    };
    for entry in menu.entries {
        match entry {
            MenuEntry::Item(command) => {
                let item = UiMenuItem::of(*command);
                let made = own_item(app, item)?;
                built.append(&made)?;
                items.push((item, made));
            }
            MenuEntry::System(system) => built.append(&system_item(app, *system)?)?,
        }
    }
    Ok(built)
}

/// One of llamatron's own items, named by its command, with its title and shortcut.
fn own_item<R: Runtime>(app: &AppHandle<R>, item: UiMenuItem) -> tauri::Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        item_id(item),
        item.title,
        IS_MENU_ENABLED,
        item.shortcut.map(accelerator),
    )
}

/// The system's own Edit item under its action's title, with the system's shortcut. The system greys it and sends it
/// to the web view, which acts on a text box's text; anywhere else the page passes it on to llamatron's action.
fn system_item<R: Runtime>(
    app: &AppHandle<R>,
    system: SystemMenuItem,
) -> tauri::Result<PredefinedMenuItem<R>> {
    let title = Some(UiMenuItem::of(system.command()).title);
    match system {
        SystemMenuItem::Cut => PredefinedMenuItem::cut(app, title),
        SystemMenuItem::Copy => PredefinedMenuItem::copy(app, title),
        SystemMenuItem::Paste => PredefinedMenuItem::paste(app, title),
        SystemMenuItem::Delete => PredefinedMenuItem::delete(app, title),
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

/// An item chosen, sent to the window as the input it sends.
pub(crate) fn choose_menu_item<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    let Some(built) = app.try_state::<UiMenuItems<R>>() else {
        return;
    };
    let chosen = built.items.iter().find(|(_, handle)| handle.id() == event.id());
    if let Some((item, _)) = chosen {
        push(app, item.chosen());
    }
}

/// Each item greyed or not as its command now stands, set only where that changed; nothing where the program has no
/// menu bar, as in the tests.
pub(crate) fn grey_menu_items<R: Runtime>(app: &AppHandle<R>) {
    let Some(built) = app.try_state::<UiMenuItems<R>>() else {
        return;
    };
    let items: Vec<UiMenuItem> = built.items.iter().map(|(item, _)| *item).collect();
    let session = app.state::<UiSessionThread>();
    let asked = session.run(move |window| {
        items.iter().map(|item| window.can_act(item.command)).collect::<Vec<_>>()
    });
    let (Ok(applying), Ok(mut enabled)) = (asked, built.enabled.lock()) else {
        return;
    };
    for (((_, handle), applies), was) in built.items.iter().zip(applying).zip(enabled.iter_mut()) {
        if applies != *was && handle.set_enabled(applies).is_ok() {
            *was = applies;
        }
    }
}

/// The item's name: its command's, as the page names it.
fn item_id(item: UiMenuItem) -> String {
    let named = serde_json::to_value(item.command).ok();
    named.and_then(|name| name.as_str().map(str::to_string)).unwrap_or_default()
}

/// A shortcut in the words the menu reads: its key by its name upper-cased, the slash by its word.
fn accelerator(shortcut: UiShortcut) -> String {
    let modifiers: &[&str] = if shortcut.is_shifted { &[COMMAND, SHIFT] } else { &[COMMAND] };
    let key = shortcut.key;
    let word = if key == SLASH.0 { SLASH.1.to_string() } else { key.to_uppercase().to_string() };
    let mut words: Vec<String> = modifiers.iter().map(|modifier| (*modifier).to_string()).collect();
    words.push(word);
    words.join(JOINED)
}
