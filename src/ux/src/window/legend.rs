// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legend at the foot of the glass: the key that goes back, then the page's own commands whose keys act where its
//! cursor is and do what no click on the page does; and the squares beside it (LOOP-1.2).

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::availability::CommandScope;
use llamatron_model::commands::bars::LEGEND_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::legend::LEGEND;
use llamatron_session::commands::dispatcher::CommandDispatcher;
use llamatron_session::commands::keys::command_keys;

use crate::actions::{shown_keys, title};
use crate::description::button_bar::bar_buttons;
use crate::description::legend::{UiLegendDescription, UiLegendKey};
use crate::window::UiWindow;

/// The scopes of the commands every page answers to, which the legend leaves to the keys list: the program's own and
/// the sidebar's.
const GLOBAL_SCOPES: [CommandScope; 3] =
    [CommandScope::Everywhere, CommandScope::SidebarList, CommandScope::SidebarModes];

impl UiWindow {
    /// The legend and the squares beside it: no keys, and no room for any, while it is hidden. A dialog or a dropdown
    /// open over the page leaves its keys as they were, so that the page under it never changes.
    pub(crate) fn legend(&self) -> UiLegendDescription {
        let squares = bar_buttons(&self.dispatcher(), &[LEGEND_BUTTONS]);
        let is_shown = self.session.document.global().get(&LEGEND);
        if is_shown {
            let keys = legend_of(&self.page_dispatcher());
            UiLegendDescription { squares, is_shown, keys, rooms: self.legend_rooms() }
        } else {
            UiLegendDescription { squares, ..UiLegendDescription::default() }
        }
    }
}

/// The legend of a page where a dispatcher says which of its commands' keys act: the one that goes back first, then the
/// page's own; each its keys and title, a click on it giving the command as its keys do (2474).
pub(super) fn legend_of(dispatcher: &CommandDispatcher) -> Vec<UiLegendKey> {
    let taking = dispatcher.taking_keys();
    let is_pages = |scope: CommandScope| !GLOBAL_SCOPES.contains(&scope);
    let is_shown = |command: &Command| {
        command.scope().is_some_and(is_pages) && !dispatcher.is_clicked(*command)
    };
    let back = taking.iter().filter(|command| **command == Command::Back);
    let of_page = taking.iter().filter(|command| is_shown(command));
    let entry = |command: &Command| {
        let keys = shown_keys(command_keys(*command))?;
        Some(UiLegendKey { command: *command, keys, title: title(*command).to_string() })
    };
    back.chain(of_page).filter_map(entry).collect()
}
