// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command dispatcher: which commands the keys reach where the person is, a page's taking a key before the
//! program's own, the command a key gives there, and performing a command's action.

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::action::{CommandAction, Move, PlaybackRequest, TargetKind};
use llamatron_model::commands::availability::{Availability, CommandContext, CommandScope};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Request, Target};

use crate::commands::host::CommandHost;
use crate::commands::keys::{command_keys, pressed_by};
use crate::history::HistoryDirection;
use crate::input::key::Key;
use crate::navigation::KeyRegion;

/// The page's tab before the one shown, and the one after.
pub const TAB_BEFORE: isize = -1;
pub const TAB_AFTER: isize = 1;

/// Where the keys go: to a dialog open over the page, where only the program's own commands and the lists' take them;
/// to the page; to the sidebar's list; to the sidebar above its list (its mode icons, its filter box); or to a bar of buttons: the top bar's, the page's or the sidebar's foot.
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
        KeyScope::of_region(region)
    }

    /// Where the keys go from the region that has them, as if no dialog were open: what the page under a dialog offers.
    pub fn of_region(region: KeyRegion) -> KeyScope {
        match region {
            KeyRegion::Modes | KeyRegion::Filter => KeyScope::AboveList,
            KeyRegion::List => KeyScope::SidebarList,
            KeyRegion::Page => KeyScope::Page,
            KeyRegion::TopBar | KeyRegion::Foot | KeyRegion::PageButtons => KeyScope::Bar,
        }
    }

    /// Whether the keys reach a scope's commands from here: the program's own everywhere, the others from their region,
    /// the headings that open and close from the page and from the sidebar's list alike.
    fn reaches(self, scope: CommandScope) -> bool {
        match scope {
            CommandScope::Everywhere => true,
            CommandScope::Arrange
            | CommandScope::InstrumentPage
            | CommandScope::Pattern
            | CommandScope::Steps
            | CommandScope::Tabs => self == KeyScope::Page,
            CommandScope::Sections => matches!(self, KeyScope::Page | KeyScope::SidebarList),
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

    /// Whether the keys reach a command from here: its part of the program is shown and its keys reach it.
    fn is_reached(&self, command: Command) -> bool {
        command
            .scope()
            .is_some_and(|scope| self.keys_in.reaches(scope) && scope.is_shown(&self.context))
            && command.is_keyed(&self.context)
    }

    /// Whether the keys reach a command from here and it takes them (enabled, or on).
    fn is_taking(&self, command: Command) -> bool {
        self.is_reached(command) && self.availability(command).can_act()
    }

    /// Whether a program's own command takes no keys here: a page's own command that takes keys here presses one of
    /// its keys, as the Draws page's Space does Play's.
    fn is_overridden(&self, command: Command) -> bool {
        is_everywhere(command)
            && command_keys(command)
                .keys
                .iter()
                .flat_map(|key| pressed_by(*key))
                .any(|other| !is_everywhere(other) && self.is_taking(other))
    }

    /// Some commands that take the keys here in the order a key is matched and the keys list lists them: those of the
    /// page, its tab, view or area first, the program's own last, but those a page's own command overrides.
    fn in_taking_order(&self, commands: impl Iterator<Item = Command>) -> Vec<Command> {
        let mut taking: Vec<Command> =
            commands.filter(|command| self.is_taking(*command)).collect();
        taking.sort_by_key(|command| is_everywhere(*command));
        taking.retain(|command| !self.is_overridden(*command));
        taking
    }

    /// The commands the keys reach now and that take them (enabled, or on), in the order a key is matched and the keys
    /// list lists them: those of the page, its tab, view or area first, the program's own last; a page's own command
    /// takes its keys over the program's, as the Draws page's Space does over Play, the program's command then taking
    /// none.
    pub fn taking_keys(&self) -> Vec<Command> {
        self.in_taking_order(Command::in_key_order())
    }

    /// Every key of the screen shown, each once: those that act where the person is, as `taking_keys` orders them, then
    /// the screen's own built keys that act elsewhere on it, such as Mute on Arrange's corner, and the program's
    /// disabled where the cursor stands, such as Paste with nothing copied.
    pub fn screens_keys(&self, is_built: impl Fn(Command) -> bool) -> Vec<Command> {
        let mut listed = self.taking_keys();
        let elsewhere: Vec<Command> = Command::in_key_order()
            .filter(|command| self.is_reached(*command))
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

    /// The command a key gives here: the first the keys reach that it presses and that takes it, only the commands it
    /// presses checked.
    pub fn command_for(&self, key: Key) -> Option<Command> {
        let pressed: Vec<Command> = pressed_by(key).collect();
        let in_order = Command::in_key_order().filter(|command| pressed.contains(command));
        self.in_taking_order(in_order).first().copied()
    }

    /// Perform a command, pressed with a key or chosen without one: what the session holds done here, the rest through
    /// the front end; where what it does is not built yet, the status says so.
    pub fn perform(host: &mut impl CommandHost, command: Command, key: Option<Key>) {
        Self::perform_action(host, command, command.action(), key);
    }

    /// Perform what the second click of a double click on a command's button does: its own action for the second click
    /// where it declares one, as Stop's puts the cursor on the pattern's first step, else what the command does.
    pub fn perform_second_click(host: &mut impl CommandHost, command: Command) {
        Self::perform_action(host, command, command.second_click_action(), None);
    }

    /// Perform an action of a command, pressed with a key or chosen without one.
    fn perform_action(
        host: &mut impl CommandHost,
        command: Command,
        action: Option<&'static CommandAction>,
        key: Option<Key>,
    ) {
        let Some(action) = action else { return };
        match action.clone() {
            CommandAction::NotBuilt => {
                let title = command.definition().map_or("", |definition| definition.text);
                host.session().tell_not_built(title);
            }
            CommandAction::Operation(operation, kind) => {
                if let Some(target) = target(host, kind) {
                    host.run_operation(operation, Request::new(target));
                }
            }
            CommandAction::Navigate(Move::Tab) => host.show_tab_beside(tab_step(key)),
            CommandAction::Navigate(to) => host.navigate(to),
            CommandAction::Playback(PlaybackRequest::Play | PlaybackRequest::Listen)
                if host.session().playback.is_playing() =>
            {
                host.session().stop();
            }
            CommandAction::Playback(PlaybackRequest::Stop) => host.session().stop(),
            CommandAction::Playback(PlaybackRequest::Silence) => host.session().silence(),
            CommandAction::Playback(PlaybackRequest::Play) => {
                let started = host.session().play();
                host.session().say_started(started);
            }
            CommandAction::Playback(PlaybackRequest::Listen) => {
                let started = host.session().listen();
                host.session().say_started(started);
            }
            CommandAction::Playback(PlaybackRequest::Loop) => {
                let started = host.session().loop_here();
                host.session().say_started(started);
            }
            CommandAction::HostRequest(request) => host.carry_out(request),
            CommandAction::OpenModal(modal) => host.open_modal(modal),
            CommandAction::Undo => host.session().step_history(HistoryDirection::Undo),
            CommandAction::Redo => host.session().step_history(HistoryDirection::Redo),
            CommandAction::Edit(edit) => host.edit_under_cursor(edit),
            CommandAction::Answer(answer) => host.answer_dialog(answer),
        }
    }
}

/// What an operation acts on: the set's file, the current song and the kinds of export from the session; what the
/// cursor is on from the front end.
fn target(host: &mut impl CommandHost, kind: TargetKind) -> Option<Target> {
    match kind {
        TargetKind::SetFile => Some(Target::File(host.session().set_file())),
        TargetKind::Song => Some(Target::Song),
        TargetKind::Exports => Some(Target::Exports(ExportKind::offers())),
        _ => host.target(kind),
    }
}

/// How many tabs along its row a key shows the page's tab: PgUp the one before; PgDn, or chosen without a key, the one
/// after.
fn tab_step(key: Option<Key>) -> isize {
    if key == Some(Key::PageUp) {
        TAB_BEFORE
    } else {
        TAB_AFTER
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
