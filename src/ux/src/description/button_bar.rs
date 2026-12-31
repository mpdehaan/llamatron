// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A bar of buttons, each a command of the model's table: the top bar's, a page's, the sidebar's foot.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::Bar;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::midi_marks::ButtonFace;
use llamatron_session::commands::dispatcher::CommandDispatcher;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{hint, hint_with_keys, title};

/// One button: the command it gives, its icon where it has one, the face that a button of a global setting shows in place
/// of its icon and its title, its title, what it says under the pointer, whether it is enabled, active or disabled, and
/// whether it begins a group set apart from the buttons before it.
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
    /// The cells of the widest text the face can show, whose room its text takes whatever it shows, so that its button
    /// keeps its width.
    pub widest_cells: u32,
}

impl UiButtonFace {
    /// A mark's face, its text taking the room of the widest of the texts it can show.
    pub(crate) fn from_face(face: ButtonFace, widest_cells: u32) -> UiButtonFace {
        UiButtonFace { icon: face.icon, text: face.text.to_string(), widest_cells }
    }
}

/// The buttons of some bars where the person is, in each bar's order: a button for each command not hidden, the first
/// of each group after a bar's first beginning a group.
pub fn bar_buttons(dispatcher: &CommandDispatcher, bars: &[Bar]) -> Vec<UiBarButton> {
    bars.iter().flat_map(|bar| grouped_buttons(*bar, |id| action_button(dispatcher, id))).collect()
}

/// A dialog's bar's buttons, each enabled, the first of each group after the first beginning a group.
pub fn enabled_buttons(bar: Bar) -> Vec<UiBarButton> {
    grouped_buttons(bar, |id| Some(UiBarButton::of(id, Availability::Enabled)))
}

/// The buttons that a bar's commands have, in its order, the first of each group after the first beginning a group.
pub(crate) fn grouped_buttons(
    bar: Bar,
    button_of: impl Fn(Command) -> Option<UiBarButton>,
) -> Vec<UiBarButton> {
    let mut buttons = Vec::new();
    for (at, group) in bar.groups().iter().enumerate() {
        let shown = group.iter().filter_map(|id| button_of(*id));
        for (place, mut button) in shown.enumerate() {
            button.starts_group = at > 0 && place == 0;
            buttons.push(button);
        }
    }
    buttons
}

/// A command's button where the person is, beginning no group, its hint naming the keys that reach the command there;
/// none where the command is hidden.
pub fn action_button(dispatcher: &CommandDispatcher, id: Command) -> Option<UiBarButton> {
    let availability = dispatcher.availability(id);
    (availability != Availability::Hidden).then(|| UiBarButton {
        hint: hint_with_keys(id, dispatcher.reaching_keys(id)),
        ..UiBarButton::of(id, availability)
    })
}

impl UiBarButton {
    /// A command's button as available as given, beginning no group.
    pub fn of(id: Command, availability: Availability) -> UiBarButton {
        let definition = id.definition();
        UiBarButton {
            action: id,
            icon: definition.and_then(|definition| definition.icon),
            face: None,
            title: title(id).to_string(),
            hint: hint(id),
            availability,
            starts_group: false,
        }
    }
}
