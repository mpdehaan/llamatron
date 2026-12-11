// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one table of everything a person can do in the window, a file a menu or a button bar. Each action is declared
//! once: its title, the keys it is pressed with (the tracker's own), its one place (a menu item with its shortcut, a
//! button on a bar, or a key alone), where it applies, and what it does. What a key does, the menu bar, the button
//! bars and the keys list all come from this table.

pub mod arrange;
pub mod edit;
pub mod everywhere;
pub mod instrument;
pub mod pattern;
pub mod sidebar;
pub mod transport;

#[cfg(test)]
mod tests;

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{PageName, MSG_MIDI_EXPORT_HEADING};
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_KEYS_JOINED, MSG_WINDOW_MENU_APP, MSG_WINDOW_MENU_EDIT,
    MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP, MSG_WINDOW_MENU_WINDOW, MSG_WINDOW_NOT_BUILT,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::keys::chords::KeyChord;
use crate::window::engine_request::EngineRequest;
use crate::window::UxWindow;

/// Every action, by the name the menu bar and the page send it back by.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionId {
    About,
    Quit,
    Open,
    Save,
    ExportLiveSet,
    ExportStems,
    ExportMultitrack,
    ExportClips,
    ExportGeneralMidi,
    ExportWav,
    KeysList,
    Back,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    PreviewPattern,
    Play,
    Listen,
    Stop,
    Silence,
    InsertScene,
    Fracture,
    SceneView,
    KeyswitchMap,
    ResetPart,
    StepsOrPianoRoll,
    InsertStep,
    RemoveStep,
    Size,
    Munge,
    Reconfigure,
    LoadOver,
    Chord,
    Keyswitch,
    Grab,
    Split,
    SharpOrFlat,
    EntrySize,
    New,
    Group,
    Ungroup,
    Sort,
}

/// Whether an action applies where the person is: it does; it is on already, shown lit and taking no key; it is shown
/// greyed; or it is no part of this page, and its button is not shown.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionStanding {
    Applies,
    Lit,
    Greyed,
    Absent,
}

/// Where the keys go: to the window as a whole, to the page, or to the sidebar's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionScope {
    Window,
    Page,
    Sidebar,
}

/// A bar of buttons: the top bar's, the page's (Arrange's, an instrument's, a pattern's) and the sidebar's foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonBar {
    Top,
    Arrange,
    Instrument,
    Pattern,
    SidebarFoot,
}

impl ButtonBar {
    /// The bars a page shows its own buttons on.
    pub const PAGE_BARS: [ButtonBar; 3] =
        [ButtonBar::Arrange, ButtonBar::Instrument, ButtonBar::Pattern];

    /// Where the keys must go for a button's key to reach its action.
    fn scope(self) -> ActionScope {
        match self {
            ButtonBar::Top => ActionScope::Window,
            ButtonBar::Arrange | ButtonBar::Instrument | ButtonBar::Pattern => ActionScope::Page,
            ButtonBar::SidebarFoot => ActionScope::Sidebar,
        }
    }
}

/// Whether a button begins a group of its bar, set apart from the buttons before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarGroup {
    Continues,
    Starts,
}

/// The menus of the menu bar, each with its title and the menu it opens from, none for those on the bar itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPlace {
    App,
    File,
    Export,
    ExportMidi,
    Edit,
    Window,
    Help,
}

impl MenuPlace {
    /// The menus on the bar, in its order.
    pub const ON_BAR: [MenuPlace; 5] =
        [MenuPlace::App, MenuPlace::File, MenuPlace::Edit, MenuPlace::Window, MenuPlace::Help];

    pub fn title(self) -> &'static str {
        match self {
            MenuPlace::App => MSG_WINDOW_MENU_APP,
            MenuPlace::File => MSG_WINDOW_MENU_FILE,
            MenuPlace::Export => PageName::EXPORT,
            MenuPlace::ExportMidi => MSG_MIDI_EXPORT_HEADING,
            MenuPlace::Edit => MSG_WINDOW_MENU_EDIT,
            MenuPlace::Window => MSG_WINDOW_MENU_WINDOW,
            MenuPlace::Help => MSG_WINDOW_MENU_HELP,
        }
    }

    /// The menu this one opens from.
    pub fn parent(self) -> Option<MenuPlace> {
        match self {
            MenuPlace::Export => Some(MenuPlace::File),
            MenuPlace::ExportMidi => Some(MenuPlace::Export),
            MenuPlace::App
            | MenuPlace::File
            | MenuPlace::Edit
            | MenuPlace::Window
            | MenuPlace::Help => None,
        }
    }

    /// The menu opening from `menu` that this one is, or opens from in turn; none where this one is not under it.
    pub fn under(self, menu: MenuPlace) -> Option<MenuPlace> {
        let mut place = self;
        while let Some(parent) = place.parent() {
            if parent == menu {
                return Some(place);
            }
            place = parent;
        }
        None
    }
}

/// A menu item's shortcut: its key, with Command and with Shift or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuShortcut {
    pub key: ShortcutKey,
    pub is_command: bool,
    pub is_shifted: bool,
}

impl MenuShortcut {
    /// Command and a key.
    pub const fn command(key: ShortcutKey) -> MenuShortcut {
        MenuShortcut { key, is_command: true, is_shifted: false }
    }

    /// Shift, Command and a key.
    pub const fn shifted_command(key: ShortcutKey) -> MenuShortcut {
        MenuShortcut { key, is_command: true, is_shifted: true }
    }

    /// A key alone.
    pub const fn alone(key: ShortcutKey) -> MenuShortcut {
        MenuShortcut { key, is_command: false, is_shifted: false }
    }
}

/// The keys a menu item's shortcut is made with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutKey {
    C,
    O,
    Q,
    S,
    V,
    X,
    Z,
    Slash,
    F3,
}

/// An action's one place: a menu item with its shortcut, a button on a bar, or a key alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionPlace {
    Menu(MenuPlace, Option<MenuShortcut>),
    Bar(ButtonBar, BarGroup),
    KeyAlone,
}

/// Something a person can do: its name, its title, the keys it is pressed with, its place, whether it applies where
/// the person is, and what it does there, asking the engine for what only the engine can do; none where it is not
/// built yet.
pub struct UserAction {
    pub id: ActionId,
    pub title: &'static str,
    pub keys: &'static [KeyChord],
    pub place: ActionPlace,
    pub applies: fn(&UxWindow) -> ActionStanding,
    pub does: Option<fn(&mut UxWindow) -> Vec<EngineRequest>>,
}

/// The whole table, a file's part at a time, in the order a key is matched and a menu or bar lists its items.
static ACTIONS: [&[UserAction]; 7] = [
    &everywhere::ACTIONS,
    &edit::ACTIONS,
    &transport::ACTIONS,
    &arrange::ACTIONS,
    &instrument::ACTIONS,
    &pattern::ACTIONS,
    &sidebar::ACTIONS,
];

impl UserAction {
    /// An action that applies everywhere and is not built yet; `when` and `doing` say otherwise.
    pub const fn new(
        id: ActionId,
        title: &'static str,
        keys: &'static [KeyChord],
        place: ActionPlace,
    ) -> UserAction {
        UserAction { id, title, keys, place, applies: applies_everywhere, does: None }
    }

    /// The action, applying where `applies` says.
    pub const fn when(self, applies: fn(&UxWindow) -> ActionStanding) -> UserAction {
        UserAction { applies, ..self }
    }

    /// The action, doing what `perform` does.
    pub const fn doing(self, perform: fn(&mut UxWindow) -> Vec<EngineRequest>) -> UserAction {
        UserAction { does: Some(perform), ..self }
    }

    /// Do the action, asking the engine for what only it can do; nothing where it is not built yet.
    pub fn perform(&self, window: &mut UxWindow) -> Vec<EngineRequest> {
        self.does.map(|does| does(window)).unwrap_or_default()
    }

    /// Every action, in the table's order.
    pub fn all() -> impl Iterator<Item = &'static UserAction> {
        ACTIONS.iter().flat_map(|part| part.iter())
    }

    /// The action with a name.
    pub fn find(id: ActionId) -> Option<&'static UserAction> {
        UserAction::all().find(|action| action.id == id)
    }

    /// Whether the action applies, is lit, greyed or absent where the person is.
    pub fn standing(&self, window: &UxWindow) -> ActionStanding {
        (self.applies)(window)
    }

    /// Whether a key, by the tracker's name, presses the action.
    pub fn is_pressed_by(&self, key: &str) -> bool {
        self.keys.iter().any(|chord| chord.name == key)
    }

    /// Whether the keys go where the action's keys must go: to the window as a whole, to the page or to the sidebar.
    pub fn is_reached(&self, window: &UxWindow) -> bool {
        let scope = match self.place {
            ActionPlace::Menu(..) | ActionPlace::KeyAlone => ActionScope::Window,
            ActionPlace::Bar(bar, _) => bar.scope(),
        };
        scope == ActionScope::Window || scope == window.key_scope()
    }

    /// The menu the action is an item of.
    pub fn menu(&self) -> Option<MenuPlace> {
        match self.place {
            ActionPlace::Menu(menu, _) => Some(menu),
            ActionPlace::Bar(..) | ActionPlace::KeyAlone => None,
        }
    }

    /// The shortcut of the action's menu item.
    pub fn shortcut(&self) -> Option<MenuShortcut> {
        match self.place {
            ActionPlace::Menu(_, shortcut) => shortcut,
            ActionPlace::Bar(..) | ActionPlace::KeyAlone => None,
        }
    }

    /// The action's keys as the tracker shows them, none where it has no key.
    pub fn shown_keys(&self) -> Option<String> {
        let shown: Vec<&str> = self.keys.iter().map(|chord| chord.shown).collect();
        (!shown.is_empty()).then(|| shown.join(MSG_WINDOW_KEYS_JOINED))
    }

    /// What the action's button says under the pointer: its title and its keys, and that it is not built yet where it
    /// is not.
    pub fn hint(&self) -> String {
        let hint = match self.shown_keys() {
            Some(keys) => named(
                MSG_WINDOW_ACTION_HINT,
                &[(fill::ACTION, self.title.into()), (fill::KEY, keys.as_str().into())],
            ),
            None => self.title.to_string(),
        };
        match self.does {
            Some(_) => hint,
            None => named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, hint.as_str().into())]),
        }
    }
}

/// Where an action applies everywhere.
pub fn applies_everywhere(_: &UxWindow) -> ActionStanding {
    ActionStanding::Applies
}

/// Where an action is greyed everywhere, as long as the window holds no set for it to act on.
pub fn greyed_everywhere(_: &UxWindow) -> ActionStanding {
    ActionStanding::Greyed
}

/// An action that applies where it can act, greyed where it cannot.
pub fn applies_if(can_act: bool) -> ActionStanding {
    if can_act {
        ActionStanding::Applies
    } else {
        ActionStanding::Greyed
    }
}

/// An action's standing on a page it belongs to, absent on any other page.
pub fn on_page(is_on_page: bool, standing: ActionStanding) -> ActionStanding {
    if is_on_page {
        standing
    } else {
        ActionStanding::Absent
    }
}
