// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legend at the foot of every page's glass: the page's own commands whose keys act where its cursor is (LOOP-1.2).

use llamatron_model::commands::availability::CommandScope;
use llamatron_session::commands::dispatcher::CommandDispatcher;

use crate::actions::{shown_keys, title};
use crate::description::legend::UiLegendKey;
use crate::window::UiWindow;

/// The scopes of the commands every page answers to, which the legend leaves to the keys list: the program's own and
/// the sidebar's.
const GLOBAL_SCOPES: [CommandScope; 3] =
    [CommandScope::Everywhere, CommandScope::SidebarList, CommandScope::SidebarModes];

impl UiWindow {
    /// The legend at the foot of the page shown: the page's own commands whose keys act where its cursor is. A dialog
    /// or a dropdown open over the page leaves it as it was, so that the page under it never changes.
    pub(crate) fn page_legend(&self) -> Vec<UiLegendKey> {
        legend_of(&self.page_dispatcher())
    }
}

/// The legend of a page where a dispatcher says which of its commands' keys act: each its keys and title, a click on it
/// giving the command as its keys do (2474).
pub(super) fn legend_of(dispatcher: &CommandDispatcher) -> Vec<UiLegendKey> {
    let is_pages = |scope: CommandScope| !GLOBAL_SCOPES.contains(&scope);
    let entry = |command| {
        let keys = shown_keys(dispatcher.keys(command))?;
        Some(UiLegendKey { command, keys, title: title(command).to_string() })
    };
    dispatcher
        .taking_keys()
        .into_iter()
        .filter(|command| command.scope().is_some_and(is_pages))
        .filter_map(entry)
        .collect()
}
