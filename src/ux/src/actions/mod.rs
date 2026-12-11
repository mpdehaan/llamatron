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
pub mod pattern;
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
use crate::description::page::PageDescription;
use crate::description::sidebar::ModeId;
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
    InsertTrack,
    BlankPattern,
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

/// The part of the window whose actions a file of the table holds: the window's own, Arrange's, a track's Instrument
/// side's, a pattern's page's, and the sidebar's Patterns mode's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionOwner {
    Window,
    Arrange,
    InstrumentSide,
    Pattern,
    PatternsMode,
}

impl ActionOwner {
    /// The owners, in the order a key is matched: the window's own first.
    pub const ALL: [ActionOwner; 5] = [
        ActionOwner::Window,
        ActionOwner::Arrange,
        ActionOwner::InstrumentSide,
        ActionOwner::Pattern,
        ActionOwner::PatternsMode,
    ];

    /// Its actions, in the order a key is matched.
    pub fn actions(self) -> &'static [UserAction] {
        match self {
            ActionOwner::Window => &window::ACTIONS,
            ActionOwner::Arrange => &arrange::ACTIONS,
            ActionOwner::InstrumentSide => &instrument::ACTIONS,
            ActionOwner::Pattern => &pattern::ACTIONS,
            ActionOwner::PatternsMode => &sidebar::ACTIONS,
        }
    }

    /// Whether its page, or its sidebar mode, is the one shown.
    pub fn is_shown(self, window: &UxWindow) -> bool {
        match self {
            ActionOwner::Window => true,
            ActionOwner::Arrange => matches!(window.describe_page(), PageDescription::Arrange(_)),
            ActionOwner::InstrumentSide => is_on_instrument_side(window),
            ActionOwner::Pattern => window.page_address().is_pattern(),
            ActionOwner::PatternsMode => window
                .sidebar()
                .modes
                .iter()
                .any(|mode| mode.is_chosen && mode.id == ModeId::Patterns),
        }
    }

    /// Where the keys must go to reach its actions.
    pub fn key_scope(self) -> ActionScope {
        match self {
            ActionOwner::Window => ActionScope::Window,
            ActionOwner::Arrange | ActionOwner::InstrumentSide | ActionOwner::Pattern => {
                ActionScope::Page
            }
            ActionOwner::PatternsMode => ActionScope::Sidebar,
        }
    }
}

/// Something a person can do: its name, its title, the keys it is pressed with, whether it applies where its owner
/// is shown, and what it does there, asking the engine for what only the engine can do; none where it is not built
/// yet.
pub struct UserAction {
    pub id: ActionId,
    pub title: &'static str,
    pub keys: &'static [KeyChord],
    applies: fn(&UxWindow) -> ActionStanding,
    pub does: Option<fn(&mut UxWindow) -> Vec<EngineRequest>>,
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
    pub const fn doing(self, perform: fn(&mut UxWindow) -> Vec<EngineRequest>) -> UserAction {
        UserAction { does: Some(perform), ..self }
    }

    /// Do the action, asking the engine for what only it can do; nothing where it is not built yet.
    pub fn perform(&self, window: &mut UxWindow) -> Vec<EngineRequest> {
        self.does.map(|does| does(window)).unwrap_or_default()
    }

    /// Every action, in the order a key is matched.
    pub fn all() -> impl Iterator<Item = &'static UserAction> {
        ActionOwner::ALL.into_iter().flat_map(ActionOwner::actions)
    }

    /// Whether a key, by the tracker's name, presses the action.
    pub fn is_pressed_by(&self, key: &str) -> bool {
        self.keys.iter().any(|chord| chord.name == key)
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

/// The action with a name, and its owner.
pub fn find(id: ActionId) -> Option<(ActionOwner, &'static UserAction)> {
    let owned = ActionOwner::ALL
        .into_iter()
        .flat_map(|owner| owner.actions().iter().map(move |action| (owner, action)));
    owned.into_iter().find(|(_, action)| action.id == id)
}

/// An action's standing where the person is: absent where its owner is not shown, else what it says of itself.
pub fn standing(window: &UxWindow, id: ActionId) -> ActionStanding {
    match find(id) {
        Some((owner, action)) if owner.is_shown(window) => (action.applies)(window),
        _ => ActionStanding::Absent,
    }
}

/// The actions the keys reach now and that apply, in the order a key is matched.
pub fn taking_keys(window: &UxWindow) -> impl Iterator<Item = &'static UserAction> + '_ {
    let scope = window.key_scope();
    let reached = ActionOwner::ALL.into_iter().filter(move |owner| {
        let reach = owner.key_scope();
        (reach == ActionScope::Window || reach == scope) && owner.is_shown(window)
    });
    let actions = reached.flat_map(ActionOwner::actions);
    actions.filter(move |action| (action.applies)(window) == ActionStanding::Applies)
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

/// An action that applies where it can act, greyed where it cannot.
pub fn applies_if(can_act: bool) -> ActionStanding {
    if can_act {
        ActionStanding::Applies
    } else {
        ActionStanding::Greyed
    }
}
