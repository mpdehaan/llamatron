// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legend at the foot of the glass: the key that goes back, then the commands of the page, or of the window or dialog
//! open over it, whose keys act where its cursor is and do what no click there does; and the squares beside it
//! (LOOP-1.2).

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::availability::{Availability, CommandScope};
use llamatron_model::commands::bars::LEGEND_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::legend::LEGEND;
use llamatron_session::commands::dispatcher::CommandDispatcher;

use crate::actions::shown_keys;
use crate::description::button_bar::bar_buttons;
use crate::description::legend::{UiLegendDescription, UiLegendKey};
use crate::window::UiWindow;

/// The scopes of the commands every page answers to, which the legend leaves to the keys list: the program's own and
/// the sidebar's.
const GLOBAL_SCOPES: [CommandScope; 3] =
    [CommandScope::Everywhere, CommandScope::SidebarList, CommandScope::SidebarModes];

impl UiWindow {
    pub(super) fn is_legend_shown(&self) -> bool {
        self.session.document.global().get(&LEGEND)
    }

    /// The legend, in the rooms of the page on the glass, and the squares beside it: no keys while it is hidden. While a
    /// window, a dialog or a dropdown is open over the page, its keys are those that act there; the rooms stay the
    /// page's, so that the page under it does not move.
    pub(crate) fn legend(&self, rooms: Vec<Vec<UiLegendKey>>) -> UiLegendDescription {
        let dispatcher = self.dispatcher();
        let is_shown = self.is_legend_shown();
        let keys = if is_shown { legend_of(&dispatcher) } else { Vec::new() };
        let squares = bar_buttons(&dispatcher, &[LEGEND_BUTTONS]);
        UiLegendDescription { squares, is_shown, keys, rooms }
    }
}

/// The legend where a dispatcher says which commands' keys act: the one that goes back first, then those of the page or
/// of the dialog over it; each its keys and title, a click on it giving the command as its keys do (2474).
pub(super) fn legend_of(dispatcher: &CommandDispatcher) -> Vec<UiLegendKey> {
    let taking = dispatcher.taking_keys();
    let is_pages = |scope: CommandScope| !GLOBAL_SCOPES.contains(&scope);
    let is_shown = |command: &Command| {
        let is_own = command.scope().is_some_and(is_pages) || dispatcher.is_of_dialog(*command);
        let is_idle = dispatcher.availability(*command) == Availability::Idle;
        is_own && !is_idle && !dispatcher.is_clicked(*command)
    };
    let back = taking.iter().filter(|command| **command == Command::Back);
    let own = taking.iter().filter(|command| is_shown(command));
    let entry = |command: &Command| {
        let keys = shown_keys(&dispatcher.acting_keys(*command))?;
        Some(UiLegendKey { command: *command, keys, title: dispatcher.text(*command).to_string() })
    };
    back.chain(own).filter_map(entry).collect()
}
