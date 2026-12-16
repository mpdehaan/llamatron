// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command dispatcher: which commands the keys reach where the person is, a page's taking a key before the
//! program's own, and the command a key gives there.

use llamatron_model::commands::availability::{Availability, CommandContext, CommandScope};
use llamatron_model::commands::command::Command;

use crate::commands::keys::command_keys;
use crate::input::key::Key;
use crate::navigation::KeyRegion;

/// Where the keys go: to a dialog open over the page, where only the program's own commands and the lists' take them;
/// to the page; to the sidebar's list; to the sidebar above its list (its mode icons, its group's name, its filter
/// box); or to a bar of buttons: the top bar's, the page's or the sidebar's foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyScope {
    Dialog,
    Page,
    SidebarList,
    AboveList,
    Bar,
}

impl KeyScope {
    /// Where the keys go, from the region that has them and whether a dialog is open over the page.
    pub fn of(region: KeyRegion, has_dialog: bool) -> KeyScope {
        if has_dialog {
            return KeyScope::Dialog;
        }
        match region {
            KeyRegion::Modes | KeyRegion::Group | KeyRegion::Filter => KeyScope::AboveList,
            KeyRegion::List => KeyScope::SidebarList,
            KeyRegion::Page => KeyScope::Page,
            KeyRegion::TopBar | KeyRegion::Foot | KeyRegion::PageButtons => KeyScope::Bar,
        }
    }

    /// Whether the keys reach a scope's commands from here: the program's own everywhere, the others from their region.
    fn reaches(self, scope: CommandScope) -> bool {
        match scope {
            CommandScope::Everywhere => true,
            CommandScope::Arrange
            | CommandScope::InstrumentSide
            | CommandScope::Pattern
            | CommandScope::Sections => self == KeyScope::Page,
            CommandScope::SidebarList => self == KeyScope::SidebarList,
            CommandScope::SidebarModes => {
                matches!(self, KeyScope::SidebarList | KeyScope::AboveList)
            }
            CommandScope::Lists => {
                matches!(self, KeyScope::SidebarList | KeyScope::AboveList | KeyScope::Dialog)
            }
        }
    }
}

/// The dispatcher where the person is: the facts the commands' availability reads, and where the keys go.
pub struct CommandDispatcher {
    context: CommandContext,
    keys_in: KeyScope,
}

impl CommandDispatcher {
    pub fn new(context: CommandContext, keys_in: KeyScope) -> CommandDispatcher {
        CommandDispatcher { context, keys_in }
    }

    /// Whether a command can be used where the person is.
    pub fn availability(&self, command: Command) -> Availability {
        command.availability(&self.context)
    }

    /// Where the keys go.
    pub fn keys_in(&self) -> KeyScope {
        self.keys_in
    }

    /// The commands the keys reach from here whose part of the program is shown and whose keys reach them, in the
    /// order a key is matched.
    fn reached(&self) -> impl Iterator<Item = Command> + '_ {
        Command::in_key_order().filter(|command| {
            command
                .scope()
                .is_some_and(|scope| self.keys_in.reaches(scope) && scope.is_shown(&self.context))
                && command.is_keyed(&self.context)
        })
    }

    /// The commands the keys reach now and that are enabled, in the order a key is matched and the keys list lists them:
    /// those of the page, its tab, view or area first, the program's own last; a page's own command takes its keys over
    /// the program's, as the Draws page's Space does over Play, the program's command then taking none.
    pub fn taking_keys(&self) -> Vec<Command> {
        let mut enabled: Vec<Command> = self
            .reached()
            .filter(|command| self.availability(*command) == Availability::Enabled)
            .collect();
        enabled.sort_by_key(|command| is_everywhere(*command));
        let pages_keys: Vec<Key> = enabled
            .iter()
            .filter(|command| !is_everywhere(**command))
            .flat_map(|command| command_keys(*command).keys.iter().copied())
            .collect();
        enabled.retain(|command| !is_everywhere(*command) || !presses_any(*command, &pages_keys));
        enabled
    }

    /// Every key of the screen shown, each once: those that act where the person is, as `taking_keys` orders them, then
    /// the screen's own built keys that act elsewhere on it, such as Mute on Arrange's corner, and the program's
    /// disabled where the cursor stands, such as Paste with nothing copied.
    pub fn screens_keys(&self, is_built: impl Fn(Command) -> bool) -> Vec<Command> {
        let mut listed = self.taking_keys();
        let elsewhere: Vec<Command> = self
            .reached()
            .filter(|command| {
                let availability = self.availability(*command);
                let is_screens = availability == Availability::Disabled
                    || (availability == Availability::Hidden && !is_everywhere(*command));
                is_screens && is_built(*command)
            })
            .collect();
        for command in elsewhere {
            let is_taken = listed
                .iter()
                .any(|each| command_keys(command).keys.iter().any(|key| presses(*each, *key)));
            if !is_taken {
                listed.push(command);
            }
        }
        listed
    }

    /// The command a key gives here: the first the keys reach that it presses and that is enabled.
    pub fn command_for(&self, key: Key) -> Option<Command> {
        self.taking_keys().into_iter().find(|command| presses(*command, key))
    }
}

/// Whether a command is the program's own, reached from everywhere.
fn is_everywhere(command: Command) -> bool {
    command.scope() == Some(CommandScope::Everywhere)
}

/// Whether a key presses a command.
fn presses(command: Command, key: Key) -> bool {
    command_keys(command).keys.contains(&key)
}

/// Whether any of some keys presses a command.
fn presses_any(command: Command, keys: &[Key]) -> bool {
    keys.iter().any(|key| presses(command, *key))
}
