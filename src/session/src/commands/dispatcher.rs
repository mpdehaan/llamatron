// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command dispatcher: which commands the keys reach where the person is, a page's taking a key before the
//! program's own, the command a key gives there, and performing a command's action.

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::action::{CommandAction, Move, PlaybackRequest, TargetKind};
use llamatron_model::commands::availability::{Availability, CommandContext, CommandScope, Fact};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Request, Target};

use crate::commands::host::CommandHost;
use crate::commands::keys::{command_keys, pressed_by};
use crate::commands::pending_pages::pending_page;
use crate::history::HistoryDirection;
use crate::input::key::Key;
use crate::navigation::KeyRegion;

/// A step back along a row, such as to the tab before the one shown, or up; and one on, or down.
pub const BACK_ONE: isize = -1;
pub const ON_ONE: isize = 1;

/// Where the keys go: to a dialog open over the page, where only the program's own commands and the lists' take them;
/// to a row picked up on the page, which only its own commands and the program's own reach; to the page; to the
/// sidebar's list; to its filter box; or to a bar of buttons: the top bar's, the page's or the sidebar's foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyScope {
    Dialog,
    CarriedRow,
    Page,
    SidebarList,
    Filter,
    Bar,
}

impl KeyScope {
    /// Where the keys go from the region that has them, as if no dialog were open: what the page under a dialog offers.
    pub fn of_region(region: KeyRegion) -> KeyScope {
        match region {
            KeyRegion::Filter => KeyScope::Filter,
            KeyRegion::List => KeyScope::SidebarList,
            KeyRegion::Page => KeyScope::Page,
            KeyRegion::TopBar
            | KeyRegion::ContextBar
            | KeyRegion::Foot
            | KeyRegion::PageButtons => KeyScope::Bar,
        }
    }

    /// Whether the keys reach a scope's commands from here: the program's own everywhere, the others from their region,
    /// the headings that open and close from the page and from the sidebar's list alike.
    fn reaches(self, scope: CommandScope) -> bool {
        match scope {
            CommandScope::Everywhere => true,
            CommandScope::Arrange
            | CommandScope::InstrumentPage
            | CommandScope::Plugin
            | CommandScope::Pattern
            | CommandScope::Steps
            | CommandScope::Tabs
            | CommandScope::Values => self == KeyScope::Page,
            CommandScope::MovedRows => matches!(self, KeyScope::Page | KeyScope::CarriedRow),
            CommandScope::Sections => matches!(self, KeyScope::Page | KeyScope::SidebarList),
            CommandScope::SidebarList => self == KeyScope::SidebarList,
            CommandScope::SidebarModes => {
                matches!(self, KeyScope::SidebarList | KeyScope::Filter)
            }
            CommandScope::Lists => {
                matches!(self, KeyScope::SidebarList | KeyScope::Filter | KeyScope::Dialog)
            }
            CommandScope::Items => {
                matches!(self, KeyScope::Page | KeyScope::SidebarList | KeyScope::Dialog)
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

    /// Whether a click on the page does what a command does where the person is.
    pub fn is_clicked(&self, command: Command) -> bool {
        command.is_clicked(&self.context)
    }

    /// Where the keys go.
    pub fn keys_in(&self) -> KeyScope {
        self.keys_in
    }

    /// Whether the keys reach a part of the program from here: it is shown, and they are where its commands take them.
    fn reaches(&self, part: CommandScope) -> bool {
        self.keys_in.reaches(part) && part.is_shown(&self.context)
    }

    /// The keys a command is pressed with here: those of the part of the program the keys reach, where the command has
    /// other keys there, else its own.
    pub fn keys(&self, command: Command) -> &'static [Key] {
        let keys = command_keys(command);
        match keys.on_part {
            Some((part, others)) if self.reaches(part) => others,
            _ => keys.keys,
        }
    }

    /// The keys that reach a command from where the keys go, which its button names; none where pressing them there does
    /// something else or nothing.
    pub fn reaching_keys(&self, command: Command) -> &'static [Key] {
        if self.is_keyed(command) {
            self.keys(command)
        } else {
            &[]
        }
    }

    /// Whether a key types where the cursor is, so that it presses no command: a note's letter on a drum's notes.
    fn is_typed(&self, key: Key) -> bool {
        self.keys_in == KeyScope::Page && self.context.has(Fact::TypesNotes) && key.is_note_letter()
    }

    /// Whether a command's keys reach it from here, whether or not it waits for a dialog to close: its part of the
    /// program is shown, and there they press it and type nothing.
    fn is_keyed(&self, command: Command) -> bool {
        command.scope().is_some_and(|scope| self.reaches(scope))
            && command.is_keyed(&self.context)
            && !self.keys(command).iter().any(|key| self.is_typed(*key))
    }

    /// Whether the keys reach a command from here, and it waits for no dialog to close.
    fn is_reached(&self, command: Command) -> bool {
        !command.is_behind_dialog(&self.context) && self.is_keyed(command)
    }

    /// Whether the keys reach a command from here and it takes them (enabled, or on).
    fn is_taking(&self, command: Command) -> bool {
        self.is_reached(command) && self.availability(command).can_act()
    }

    /// Whether a key presses a command here.
    fn presses(&self, command: Command, key: Key) -> bool {
        self.keys(command).contains(&key)
    }

    /// Whether a program's own command takes no keys here: a page's own command that takes keys here presses one of
    /// its keys, as the Draws page's Space does Play's.
    fn is_overridden(&self, command: Command) -> bool {
        let is_taken = |key: Key| {
            let mut pressed = pressed_by(key).filter(|other| self.presses(*other, key));
            pressed.any(|other| !is_everywhere(other) && self.is_taking(other))
        };
        is_everywhere(command) && self.keys(command).iter().any(|key| is_taken(*key))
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
                .any(|each| self.keys(command).iter().any(|key| self.presses(*each, *key)));
            if !is_taken {
                listed.push(command);
            }
        }
        listed
    }

    /// The command a key gives here: the first the keys reach that it presses and that takes it, only the commands it
    /// presses checked.
    pub fn command_for(&self, key: Key) -> Option<Command> {
        let pressed: Vec<Command> =
            pressed_by(key).filter(|command| self.presses(*command, key)).collect();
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

    /// Perform an action of a command, pressed with a key or chosen without one. A key of a mode of the sidebar goes to
    /// its list, and its button opens the list or closes it.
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
            CommandAction::Navigate(Move::Mode(mode)) if key.is_none() => {
                host.session().navigation.press_mode_button(mode);
            }
            CommandAction::Navigate(to) => host.navigate(to, step_by(key)),
            CommandAction::Playback(request) if host.session().is_on(request) => {
                host.session().stop();
            }
            CommandAction::Playback(PlaybackRequest::Stop) => host.session().stop(),
            CommandAction::Playback(PlaybackRequest::Silence) => host.session().silence(),
            CommandAction::Playback(PlaybackRequest::OpenPlugin) => {
                host.session().open_plugin_window();
            }
            CommandAction::Playback(PlaybackRequest::MeasureLatency) => {
                host.session().measure_shown_latency();
            }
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
            CommandAction::OpenPending => {
                if let Some(address) = pending_page(host.session(), command) {
                    host.open_page(address);
                }
            }
            CommandAction::Undo => host.session().step_history(HistoryDirection::Undo),
            CommandAction::Redo => host.session().step_history(HistoryDirection::Redo),
            CommandAction::Edit(edit) => host.edit_under_cursor(edit),
            CommandAction::PressHere => {
                // Chosen without a key, its last, the one that goes on, as `]` steps a value up.
                if let Some(key) = key.or_else(|| command_keys(command).keys.last().copied()) {
                    host.press_under_cursor(key);
                }
            }
            CommandAction::Answer(answer) => host.answer_dialog(answer),
        }
    }
}

/// What an operation acts on: the set's file, the current song, the kinds of export and the pending object of the page
/// shown from the session; what the
/// cursor is on from the front end.
fn target(host: &mut impl CommandHost, kind: TargetKind) -> Option<Target> {
    match kind {
        TargetKind::SetFile => Some(Target::File(host.session().set_file())),
        TargetKind::Song => Some(Target::Song),
        TargetKind::Exports => Some(Target::Exports(ExportKind::offers())),
        TargetKind::Pending => {
            let shown = host.session().navigation.trail().top();
            shown.address.pending().cloned().map(Target::Pending)
        }
        _ => host.target(kind),
    }
}

/// Which way a command pressed with a key for each way goes: back with Shift+Tab, PgUp or Up; on with Tab, PgDn or Down, or
/// chosen without a key.
fn step_by(key: Option<Key>) -> isize {
    if matches!(key, Some(Key::ShiftTab | Key::PageUp | Key::Up)) {
        BACK_ONE
    } else {
        ON_ONE
    }
}

/// The place a step from a place among so many, past either end round to the other, as Tab goes along a row of tabs.
pub fn place_round(at: usize, by: isize, count: usize) -> usize {
    (at + count).saturating_add_signed(by).checked_rem(count).unwrap_or(at)
}

/// Whether a command is the program's own, reached from everywhere.
fn is_everywhere(command: Command) -> bool {
    command.scope() == Some(CommandScope::Everywhere)
}
