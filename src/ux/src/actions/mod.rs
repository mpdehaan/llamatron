// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one table of everything a person can do in the window, a file for each part of the window whose actions they
//! are: an action is declared once, one line, with its title, the keys it is pressed with (the tracker's own), where
//! it applies and what it does. Which bar shows which buttons is `bars`, the menu bar's tree is `menus`; what a key
//! does, the button bars, the menu bar and the keys list all come from these.

pub mod arrange;
pub mod bars;
pub mod instrument;
pub mod lists;
pub mod menus;
pub mod modes;
pub mod pattern;
pub mod sections;
pub mod sidebar;
pub mod window;

#[cfg(test)]
mod tests;

use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_KEYS_JOINED, MSG_WINDOW_NOT_BUILT,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::instrument::is_on_instrument_side;
use crate::actions::sections::has_sections;
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

/// Every action, by the name the menu bar and the page send it back by.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiActionId {
    About,
    Power,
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
    ChooseInDialog,
    Cancel,
    Back,
    Jump,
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
    InsertTrack,
    BlankPattern,
    Fracture,
    SceneView,
    SongSettings,
    KeyswitchMap,
    ResetPart,
    NextTab,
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
    Adjust,
    SongWizard,
    SetSettings,
    Export,
    Songs,
    SaveAs,
    NewSet,
    Yes,
    No,
    Add,
    Group,
    OpenOrCloseSection,
    ChooseIcon,
    ChooseMode,
    PreviousMode,
    NextMode,
    RenameRow,
    RenameGroup,
    CopyGroup,
    Toggle,
    AddClip,
    AddPattern,
    AddTrack,
    AddScene,
    Mute,
    Solo,
    RenameTrack,
    RenameScene,
    BackToArrange,
    GlassColor,
    LargerType,
    SmallerType,
    HearVoice,
    OpenInstrument,
}

/// Whether an action applies where the person is: it does; it is on already, shown lit and taking no key; it is shown
/// greyed; or it is no part of this page, and its button is not shown.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiActionStanding {
    Applies,
    Lit,
    Greyed,
    Absent,
}

/// Where the keys go: to the window as a whole, to the page, to the sidebar's list, or to the sidebar above its list
/// (its mode icons, its group's name, its filter box), or to a bar of buttons: the top bar's or the sidebar's foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiActionScope {
    Window,
    Page,
    Sidebar,
    Modes,
    Bar,
}

/// The part of the window whose actions a file of the table holds: the window's own, Arrange's, a track's Instrument
/// side's, a pattern's page's, a page's with sections that open and close, the sidebar's, each of which belongs to
/// some of its modes, the sidebar's modes', reached from its mode icons and its list alike, and the lists' edits of
/// their rows, reached from the sidebar's list and its group's name and from the songs' dropdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiActionOwner {
    Window,
    Arrange,
    InstrumentSide,
    Pattern,
    Sections,
    Sidebar,
    Modes,
    Lists,
}

impl UiActionOwner {
    /// The owners, in the order a key is matched: the window's own first.
    pub const ALL: [UiActionOwner; 8] = [
        UiActionOwner::Window,
        UiActionOwner::Arrange,
        UiActionOwner::InstrumentSide,
        UiActionOwner::Pattern,
        UiActionOwner::Sections,
        UiActionOwner::Sidebar,
        UiActionOwner::Modes,
        UiActionOwner::Lists,
    ];

    /// Its actions, in the order a key is matched.
    pub fn actions(self) -> &'static [UiUserAction] {
        match self {
            UiActionOwner::Window => &window::ACTIONS,
            UiActionOwner::Arrange => &arrange::ACTIONS,
            UiActionOwner::InstrumentSide => &instrument::ACTIONS,
            UiActionOwner::Pattern => &pattern::ACTIONS,
            UiActionOwner::Sections => &sections::ACTIONS,
            UiActionOwner::Sidebar => &sidebar::ACTIONS,
            UiActionOwner::Modes => &modes::ACTIONS,
            UiActionOwner::Lists => &lists::ACTIONS,
        }
    }

    /// Whether its page is the one shown; the window and the sidebar always are.
    pub fn is_shown(self, window: &UiWindow) -> bool {
        match self {
            UiActionOwner::Window
            | UiActionOwner::Sidebar
            | UiActionOwner::Modes
            | UiActionOwner::Lists => true,
            UiActionOwner::Arrange => *window.page_address() == UiPageAddress::Arrange,
            UiActionOwner::InstrumentSide => is_on_instrument_side(window),
            UiActionOwner::Pattern => window.page_address().is_pattern(),
            UiActionOwner::Sections => has_sections(window),
        }
    }

    /// Whether the keys reach its actions where they go: the window's own everywhere, the others in their region.
    pub fn is_reached_from(self, scope: UiActionScope) -> bool {
        match self {
            UiActionOwner::Window => true,
            UiActionOwner::Arrange
            | UiActionOwner::InstrumentSide
            | UiActionOwner::Pattern
            | UiActionOwner::Sections => scope == UiActionScope::Page,
            UiActionOwner::Sidebar => scope == UiActionScope::Sidebar,
            UiActionOwner::Modes => matches!(scope, UiActionScope::Sidebar | UiActionScope::Modes),
            UiActionOwner::Lists => {
                matches!(
                    scope,
                    UiActionScope::Sidebar | UiActionScope::Modes | UiActionScope::Window
                )
            }
        }
    }
}

/// What an action does, given the key it was pressed with, none where it was chosen from the menu bar or pressed as
/// a button.
pub type UiActionDoing = fn(&mut UiWindow, Option<Key>);

/// Something a person can do: its name, its title, the keys it is pressed with, whether it applies where its owner
/// is shown, and what it does there, asking the engine for what only the engine can do; none where it is not built
/// yet.
pub struct UiUserAction {
    pub id: UiActionId,
    pub title: &'static str,
    pub keys: &'static [Key],
    /// The one name its keys are shown by, where they share one, such as 1-6; none where each shows its own.
    keys_shown: Option<&'static str>,
    applies: fn(&UiWindow) -> UiActionStanding,
    pub does: Option<UiActionDoing>,
    /// Whether its keys reach it where it applies; where they do not, it is done only by its button or menu item.
    keyed: fn(&UiWindow) -> bool,
}

impl UiUserAction {
    /// An action that applies wherever its owner is shown and is not built yet; `when` and `doing` say otherwise.
    pub const fn new(id: UiActionId, title: &'static str, keys: &'static [Key]) -> UiUserAction {
        UiUserAction {
            id,
            title,
            keys,
            keys_shown: None,
            applies: applies_everywhere,
            does: None,
            keyed: keyed_everywhere,
        }
    }

    /// The action, applying where `applies` says.
    pub const fn when(self, applies: fn(&UiWindow) -> UiActionStanding) -> UiUserAction {
        UiUserAction { applies, ..self }
    }

    /// The action, its keys reaching it only where `keyed` says, as a tab's own keys on that tab alone.
    pub const fn keyed_when(self, keyed: fn(&UiWindow) -> bool) -> UiUserAction {
        UiUserAction { keyed, ..self }
    }

    /// The action, its keys shown together by one name.
    pub const fn shown_as(self, keys_shown: &'static str) -> UiUserAction {
        UiUserAction { keys_shown: Some(keys_shown), ..self }
    }

    /// The action, doing what `perform` does.
    pub const fn doing(self, perform: UiActionDoing) -> UiUserAction {
        UiUserAction { does: Some(perform), ..self }
    }

    /// Do the action, pressed with a key or chosen without one, asking the engine for what only it can do; nothing
    /// where it is not built yet.
    pub fn perform(&self, window: &mut UiWindow, key: Option<Key>) {
        if let Some(does) = self.does {
            does(window, key);
        }
    }

    /// Every action, in the order a key is matched.
    #[cfg(test)]
    pub fn all() -> impl Iterator<Item = &'static UiUserAction> {
        UiActionOwner::ALL.into_iter().flat_map(UiActionOwner::actions)
    }

    /// Whether a key presses the action.
    pub fn is_pressed_by(&self, key: Key) -> bool {
        self.keys.contains(&key)
    }

    /// The action's keys as a person reads them, a name shared by several keys (such as 1-6) once; none where it has no
    /// key that shows.
    pub fn shown_keys(&self) -> Option<String> {
        if let Some(shown) = self.keys_shown {
            return Some(shown.to_string());
        }
        let mut shown: Vec<String> = self.keys.iter().filter_map(|key| key.shown()).collect();
        shown.dedup();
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

/// The action with a name, and its owner.
pub fn find(id: UiActionId) -> Option<(UiActionOwner, &'static UiUserAction)> {
    let owned = UiActionOwner::ALL
        .into_iter()
        .flat_map(|owner| owner.actions().iter().map(move |action| (owner, action)));
    owned.into_iter().find(|(_, action)| action.id == id)
}

/// An action's standing where the person is: absent where its owner is not shown, else what it says of itself.
pub fn standing(window: &UiWindow, id: UiActionId) -> UiActionStanding {
    match find(id) {
        Some((owner, action)) if owner.is_shown(window) => (action.applies)(window),
        _ => UiActionStanding::Absent,
    }
}

/// The actions the keys reach now and that apply, in the order a key is matched and the keys list lists them: those of
/// the page, its tab, view or area first, the window's last; a page's own action takes its keys over the window's, as
/// the Draws page's Space does over Play, the window's action then taking none.
pub fn taking_keys(window: &UiWindow) -> impl Iterator<Item = &'static UiUserAction> {
    taking_keys_from(window, window.key_scope())
}

/// The actions the keys would reach from a scope and that apply, as `taking_keys` orders them.
pub fn taking_keys_from(
    window: &UiWindow,
    scope: UiActionScope,
) -> impl Iterator<Item = &'static UiUserAction> {
    let reached = UiActionOwner::ALL
        .into_iter()
        .filter(move |owner| owner.is_reached_from(scope) && owner.is_shown(window));
    let owned = reached.flat_map(|owner| owner.actions().iter().map(move |action| (owner, action)));
    let mut applying: Vec<(UiActionOwner, &'static UiUserAction)> =
        owned.filter(|(_, action)| (action.applies)(window) == UiActionStanding::Applies).collect();
    applying.retain(|(_, action)| (action.keyed)(window));
    applying.sort_by_key(|(owner, _)| *owner == UiActionOwner::Window);
    let pages_keys: Vec<Key> = applying
        .iter()
        .filter(|(owner, _)| *owner != UiActionOwner::Window)
        .flat_map(|(_, action)| action.keys.iter().copied())
        .collect();
    let is_taken =
        move |action: &UiUserAction| pages_keys.iter().any(|key| action.is_pressed_by(*key));
    let free = applying
        .into_iter()
        .filter(move |(owner, action)| *owner != UiActionOwner::Window || !is_taken(action));
    free.map(|(_, action)| action)
}

/// Every key of the screen shown, each once: those that act where the person is, as `taking_keys` orders them, then the
/// screen's own built keys that act elsewhere on it, such as Mute on Arrange's corner, and the window's greyed where the
/// cursor stands, such as Paste with nothing copied.
pub fn screens_keys(window: &UiWindow) -> Vec<&'static UiUserAction> {
    let mut listed: Vec<&'static UiUserAction> = taking_keys(window).collect();
    let scope = window.key_scope();
    let reached = UiActionOwner::ALL
        .into_iter()
        .filter(|owner| owner.is_reached_from(scope) && owner.is_shown(window));
    let elsewhere =
        reached.flat_map(|owner| owner.actions().iter().map(move |action| (owner, action)));
    let elsewhere = elsewhere.filter(|(owner, action)| {
        let standing = (action.applies)(window);
        let is_screens = standing == UiActionStanding::Greyed
            || (standing == UiActionStanding::Absent && *owner != UiActionOwner::Window);
        action.does.is_some() && is_screens && (action.keyed)(window)
    });
    for (_, action) in elsewhere {
        let is_taken =
            listed.iter().any(|each| action.keys.iter().any(|key| each.is_pressed_by(*key)));
        if !is_taken {
            listed.push(action);
        }
    }
    listed
}

/// The action a key does here: the first the keys reach that it presses and that applies.
pub fn action_for(window: &UiWindow, key: Key) -> Option<&'static UiUserAction> {
    taking_keys(window).find(|action| action.is_pressed_by(key))
}

/// Where an action applies everywhere its owner is shown.
pub fn applies_everywhere(_: &UiWindow) -> UiActionStanding {
    UiActionStanding::Applies
}

/// Where an action's keys reach it wherever it applies.
pub fn keyed_everywhere(_: &UiWindow) -> bool {
    true
}

/// Where an action is greyed everywhere, as long as the window holds no set for it to act on.
pub fn greyed_everywhere(_: &UiWindow) -> UiActionStanding {
    UiActionStanding::Greyed
}

/// An action that applies where it can act, and is no part of the page where it cannot, its button not shown.
pub fn present_if(can_act: bool) -> UiActionStanding {
    if can_act {
        UiActionStanding::Applies
    } else {
        UiActionStanding::Absent
    }
}

/// An action that applies where it can act, greyed where it cannot.
pub fn applies_if(can_act: bool) -> UiActionStanding {
    if can_act {
        UiActionStanding::Applies
    } else {
        UiActionStanding::Greyed
    }
}
