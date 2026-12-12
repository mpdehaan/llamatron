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
pub mod menus;
pub mod modes;
pub mod pattern;
pub mod sections;
pub mod sidebar;
pub mod window;

#[cfg(test)]
mod tests;

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    MSG_WINDOW_ACTION_HINT, MSG_WINDOW_KEYS_JOINED, MSG_WINDOW_NOT_BUILT,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::instrument::is_on_instrument_side;
use crate::actions::sections::has_sections;
use crate::description::page::PageDescription;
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
    ChooseInDialog,
    Cancel,
    Back,
    FocusArea,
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
    Adjust,
    SongWizard,
    SetSettings,
    Export,
    Songs,
    SaveSong,
    SaveSongAs,
    DeleteSong,
    Yes,
    No,
    Add,
    Group,
    Ungroup,
    Sort,
    OpenOrCloseSection,
    ChooseIcon,
    ChooseMode,
    PreviousMode,
    NextMode,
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

/// Where the keys go: to the window as a whole, to the page, to the sidebar's list, or to the sidebar above its list
/// (its mode icons, its group's name, its filter box), or to the top bar's buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionScope {
    Window,
    Page,
    Sidebar,
    Modes,
    TopBar,
}

/// The part of the window whose actions a file of the table holds: the window's own, Arrange's, a track's Instrument
/// side's, a pattern's page's, a page's with sections that open and close, the sidebar's, each of which belongs to
/// some of its modes, and the sidebar's modes', reached from its mode icons and its list alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionOwner {
    Window,
    Arrange,
    InstrumentSide,
    Pattern,
    Sections,
    Sidebar,
    Modes,
}

impl ActionOwner {
    /// The owners, in the order a key is matched: the window's own first.
    pub const ALL: [ActionOwner; 7] = [
        ActionOwner::Window,
        ActionOwner::Arrange,
        ActionOwner::InstrumentSide,
        ActionOwner::Pattern,
        ActionOwner::Sections,
        ActionOwner::Sidebar,
        ActionOwner::Modes,
    ];

    /// Its actions, in the order a key is matched.
    pub fn actions(self) -> &'static [UserAction] {
        match self {
            ActionOwner::Window => &window::ACTIONS,
            ActionOwner::Arrange => &arrange::ACTIONS,
            ActionOwner::InstrumentSide => &instrument::ACTIONS,
            ActionOwner::Pattern => &pattern::ACTIONS,
            ActionOwner::Sections => &sections::ACTIONS,
            ActionOwner::Sidebar => &sidebar::ACTIONS,
            ActionOwner::Modes => &modes::ACTIONS,
        }
    }

    /// Whether its page is the one shown; the window and the sidebar always are.
    pub fn is_shown(self, window: &UxWindow) -> bool {
        match self {
            ActionOwner::Window | ActionOwner::Sidebar | ActionOwner::Modes => true,
            ActionOwner::Arrange => matches!(window.describe_page(), PageDescription::Arrange(_)),
            ActionOwner::InstrumentSide => is_on_instrument_side(window),
            ActionOwner::Pattern => window.page_address().is_pattern(),
            ActionOwner::Sections => has_sections(window),
        }
    }

    /// Whether the keys reach its actions where they go: the window's own everywhere, the others in their region.
    pub fn is_reached_from(self, scope: ActionScope) -> bool {
        match self {
            ActionOwner::Window => true,
            ActionOwner::Arrange
            | ActionOwner::InstrumentSide
            | ActionOwner::Pattern
            | ActionOwner::Sections => scope == ActionScope::Page,
            ActionOwner::Sidebar => scope == ActionScope::Sidebar,
            ActionOwner::Modes => matches!(scope, ActionScope::Sidebar | ActionScope::Modes),
        }
    }
}

/// What an action does, given the key it was pressed with, none where it was chosen from the menu bar or pressed as
/// a button, and what it asks the engine for.
pub type ActionDoing = fn(&mut UxWindow, Option<&KeyChord>) -> Vec<EngineRequest>;

/// Something a person can do: its name, its title, the keys it is pressed with, whether it applies where its owner
/// is shown, and what it does there, asking the engine for what only the engine can do; none where it is not built
/// yet.
pub struct UserAction {
    pub id: ActionId,
    pub title: &'static str,
    pub keys: &'static [KeyChord],
    applies: fn(&UxWindow) -> ActionStanding,
    pub does: Option<ActionDoing>,
}

impl UserAction {
    /// An action that applies wherever its owner is shown and is not built yet; `when` and `doing` say otherwise.
    pub const fn new(id: ActionId, title: &'static str, keys: &'static [KeyChord]) -> UserAction {
        UserAction { id, title, keys, applies: applies_everywhere, does: None }
    }

    /// The action, applying where `applies` says.
    pub const fn when(self, applies: fn(&UxWindow) -> ActionStanding) -> UserAction {
        UserAction { applies, ..self }
    }

    /// The action, doing what `perform` does.
    pub const fn doing(self, perform: ActionDoing) -> UserAction {
        UserAction { does: Some(perform), ..self }
    }

    /// Do the action, pressed with a key or chosen without one, asking the engine for what only it can do; nothing
    /// where it is not built yet.
    pub fn perform(&self, window: &mut UxWindow, key: Option<&KeyChord>) -> Vec<EngineRequest> {
        self.does.map(|does| does(window, key)).unwrap_or_default()
    }

    /// The action's key by the tracker's name for it, none where it has no such key.
    pub fn chord(&self, key: &str) -> Option<&'static KeyChord> {
        self.keys.iter().find(|chord| chord.name == key)
    }

    /// Every action, in the order a key is matched.
    pub fn all() -> impl Iterator<Item = &'static UserAction> {
        ActionOwner::ALL.into_iter().flat_map(ActionOwner::actions)
    }

    /// Whether a key, by the tracker's name, presses the action.
    pub fn is_pressed_by(&self, key: &str) -> bool {
        self.chord(key).is_some()
    }

    /// The action's keys as the tracker shows them, a name shared by several keys (such as 1-8) once; none where it
    /// has no key.
    pub fn shown_keys(&self) -> Option<String> {
        let mut shown: Vec<&str> = self.keys.iter().map(|chord| chord.shown).collect();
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
pub fn find(id: ActionId) -> Option<(ActionOwner, &'static UserAction)> {
    let owned = ActionOwner::ALL
        .into_iter()
        .flat_map(|owner| owner.actions().iter().map(move |action| (owner, action)));
    owned.into_iter().find(|(_, action)| action.id == id)
}

/// Whether an action is the page's own key alone: no part of the window's own, which work everywhere, and listed by
/// no bar and no menu.
pub fn is_page_key(id: ActionId) -> bool {
    let is_listed = bars::bar_actions()
        .chain(menus::MENU_BAR.iter().flat_map(menus::Menu::actions))
        .any(|listed| listed == id);
    let is_windows = find(id).is_some_and(|(owner, _)| owner == ActionOwner::Window);
    !is_listed && !is_windows
}

/// An action's standing where the person is: absent where its owner is not shown, else what it says of itself.
pub fn standing(window: &UxWindow, id: ActionId) -> ActionStanding {
    match find(id) {
        Some((owner, action)) if owner.is_shown(window) => (action.applies)(window),
        _ => ActionStanding::Absent,
    }
}

/// The actions the keys reach now and that apply, in the order a key is matched and the keys list lists them: those of
/// the page, its tab, view or area first, the window's last; a page's own action takes its keys over the window's, as
/// the Draws page's Space does over Play, the window's action then taking none.
pub fn taking_keys(window: &UxWindow) -> impl Iterator<Item = &'static UserAction> {
    let scope = window.key_scope();
    let reached = ActionOwner::ALL
        .into_iter()
        .filter(move |owner| owner.is_reached_from(scope) && owner.is_shown(window));
    let owned = reached.flat_map(|owner| owner.actions().iter().map(move |action| (owner, action)));
    let mut applying: Vec<(ActionOwner, &'static UserAction)> =
        owned.filter(|(_, action)| (action.applies)(window) == ActionStanding::Applies).collect();
    applying.sort_by_key(|(owner, _)| *owner == ActionOwner::Window);
    let pages_keys: Vec<&str> = applying
        .iter()
        .filter(|(owner, _)| *owner != ActionOwner::Window)
        .flat_map(|(_, action)| action.keys.iter().map(|chord| chord.name))
        .collect();
    let is_taken =
        move |action: &UserAction| pages_keys.iter().any(|key| action.is_pressed_by(key));
    let free = applying
        .into_iter()
        .filter(move |(owner, action)| *owner != ActionOwner::Window || !is_taken(action));
    free.map(|(_, action)| action)
}

/// The action a key, by the tracker's name, does here: the first the keys reach that it presses and that applies.
pub fn action_for(window: &UxWindow, key: &str) -> Option<&'static UserAction> {
    taking_keys(window).find(|action| action.is_pressed_by(key))
}

/// Where an action applies everywhere its owner is shown.
pub fn applies_everywhere(_: &UxWindow) -> ActionStanding {
    ActionStanding::Applies
}

/// Where an action is greyed everywhere, as long as the window holds no set for it to act on.
pub fn greyed_everywhere(_: &UxWindow) -> ActionStanding {
    ActionStanding::Greyed
}

/// An action that applies where it can act, and is no part of the page where it cannot, its button not shown.
pub fn present_if(can_act: bool) -> ActionStanding {
    if can_act {
        ActionStanding::Applies
    } else {
        ActionStanding::Absent
    }
}

/// An action that applies where it can act, greyed where it cannot.
pub fn applies_if(can_act: bool) -> ActionStanding {
    if can_act {
        ActionStanding::Applies
    } else {
        ActionStanding::Greyed
    }
}
