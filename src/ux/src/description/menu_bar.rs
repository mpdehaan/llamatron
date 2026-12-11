// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The menu bar, for the display engine to build the system's own from: its menus in order, each with its items and
//! the menus that open from it, where the first of their items stands in the table.

use crate::actions::{ActionId, ActionStanding, MenuPlace, MenuShortcut, UserAction};
use crate::window::UxWindow;

/// The menus on the bar, in its order.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuBarDescription {
    pub menus: Vec<MenuDescription>,
}

/// One menu: which it is, its title, and its entries in order. The Window menu holds none of llamatron's: the
/// engine fills it with the system's own.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuDescription {
    pub place: MenuPlace,
    pub title: String,
    pub entries: Vec<MenuEntry>,
}

/// An entry of a menu: an item, or a menu that opens from it.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuEntry {
    Item(MenuItemDescription),
    Menu(MenuDescription),
}

/// An item: the action it does, its title, its shortcut, and whether it is greyed where the person is.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuItemDescription {
    pub action: ActionId,
    pub title: String,
    pub shortcut: Option<MenuShortcut>,
    pub is_greyed: bool,
}

impl MenuBarDescription {
    /// Every item of every menu, the menus under them included.
    pub fn items(&self) -> Vec<&MenuItemDescription> {
        let mut items = Vec::new();
        let mut menus: Vec<&MenuDescription> = self.menus.iter().collect();
        while let Some(menu) = menus.pop() {
            for entry in &menu.entries {
                match entry {
                    MenuEntry::Item(item) => items.push(item),
                    MenuEntry::Menu(under) => menus.push(under),
                }
            }
        }
        items
    }
}

/// The menu bar where the person is.
pub fn menu_bar(window: &UxWindow) -> MenuBarDescription {
    MenuBarDescription {
        menus: MenuPlace::ON_BAR.iter().map(|place| menu(window, *place)).collect(),
    }
}

/// A menu: each action of the table that is its item, and each menu under it where its first item stands.
fn menu(window: &UxWindow, place: MenuPlace) -> MenuDescription {
    let mut entries = Vec::new();
    let mut opened = Vec::new();
    for action in UserAction::all() {
        let Some(at) = action.menu() else {
            continue;
        };
        if at == place {
            entries.push(MenuEntry::Item(item(window, action)));
        } else if let Some(under) = at.under(place).filter(|under| !opened.contains(under)) {
            opened.push(under);
            entries.push(MenuEntry::Menu(menu(window, under)));
        }
    }
    MenuDescription { place, title: place.title().to_string(), entries }
}

fn item(window: &UxWindow, action: &UserAction) -> MenuItemDescription {
    MenuItemDescription {
        action: action.id,
        title: action.title.to_string(),
        shortcut: action.shortcut(),
        is_greyed: action.standing(window) != ActionStanding::Applies,
    }
}
