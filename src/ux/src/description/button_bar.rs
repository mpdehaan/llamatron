// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of buttons, each a command of the model's table: the top bar's, a page's, the sidebar's foot.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::Bar;
use llamatron_model::commands::command::{ButtonFace, Command};
use llamatron_session::commands::dispatcher::CommandDispatcher;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{hint, hint_with_keys, title};

/// One button: the command it gives, its icon where it has one, the face the top bar shows in place of its icon where
/// it has one, its title, what it says under the pointer, whether it
/// is enabled, active or disabled, and whether it begins a group set apart from the buttons before it.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiBarButton {
    pub action: Command,
    pub icon: Option<Icon>,
    // Boxed: a face is rare, and a button stands in every page's description.
    pub face: Option<Box<UiButtonFace>>,
    pub title: String,
    pub hint: String,
    pub availability: Availability,
    pub starts_group: bool,
}

/// A button's face as the page reads it: the model's face, its text owned so that the page's description can be read
/// back.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiButtonFace {
    pub icon: Icon,
    pub text: String,
    /// The cells of the widest text a face whose text changes can show, whose room its text takes whatever it shows, so
    /// that its button keeps its width; none for a face whose text never changes.
    pub widest_cells: Option<u32>,
}

impl UiButtonFace {
    pub(crate) fn from_face(face: ButtonFace) -> Box<UiButtonFace> {
        Box::new(UiButtonFace { icon: face.icon, text: face.text.to_string(), widest_cells: None })
    }

    /// The face, its text taking the room of the widest of the texts it can show.
    pub(crate) fn with_room_of(mut self: Box<Self>, widest_cells: u32) -> Box<UiButtonFace> {
        self.widest_cells = Some(widest_cells);
        self
    }
}

/// The buttons of some bars where the person is, in each bar's order: a button for each command not hidden, the first
/// of each group after a bar's first beginning a group.
pub fn bar_buttons(dispatcher: &CommandDispatcher, bars: &[Bar]) -> Vec<UiBarButton> {
    let mut buttons = Vec::new();
    for bar in bars {
        for (at, group) in bar.groups().iter().enumerate() {
            let shown = group.iter().filter_map(|id| action_button(dispatcher, *id));
            for (place, mut button) in shown.enumerate() {
                button.starts_group = at > 0 && place == 0;
                buttons.push(button);
            }
        }
    }
    buttons
}

/// The buttons of one of the top bar's bars where the person is, each hint without its keys where they do not reach its
/// command from the page shown.
pub fn top_bar_buttons(dispatcher: &CommandDispatcher, bar: Bar) -> Vec<UiBarButton> {
    let mut buttons = bar_buttons(dispatcher, &[bar]);
    for button in buttons.iter_mut().filter(|button| !dispatcher.is_keyed(button.action)) {
        button.hint = hint_with_keys(button.action, &[]);
    }
    buttons
}

/// A dialog's bar's buttons, each enabled, beginning no group.
pub fn enabled_buttons(bar: Bar) -> Vec<UiBarButton> {
    bar.commands().map(|command| UiBarButton::of(command, Availability::Enabled)).collect()
}

/// A command's button where the person is, beginning no group; none where the command is hidden.
pub fn action_button(dispatcher: &CommandDispatcher, id: Command) -> Option<UiBarButton> {
    let availability = dispatcher.availability(id);
    (availability != Availability::Hidden).then(|| UiBarButton::of(id, availability))
}

impl UiBarButton {
    /// A command's button as available as given, beginning no group.
    pub fn of(id: Command, availability: Availability) -> UiBarButton {
        let definition = id.definition();
        UiBarButton {
            action: id,
            icon: definition.and_then(|definition| definition.icon),
            face: definition.and_then(|definition| definition.face).map(UiButtonFace::from_face),
            title: title(id).to_string(),
            hint: hint(id),
            availability,
            starts_group: false,
        }
    }
}
