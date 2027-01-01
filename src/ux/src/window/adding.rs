// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Ctrl+N and the sidebar's Add make a new one of where the cursor is, and making it (4010, 4016).

use llamatron_model::commands::availability::CommandContext;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::objects::setlist::new_song::NEW_SONG;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::open_dialog::OpenDialog;

use crate::actions::perform;
use crate::window::UiWindow;

/// Arrange's commands that add, the first that can be used where its cursor is doing so: what ENTER does on an empty
/// cell and on a `+`, else a track after the one under the cursor or a scene after it, as I inserts them.
const ARRANGE_COMMANDS: [Command; 5] = [
    Command::AddClip,
    Command::AddTrack,
    Command::AddScene,
    Command::InsertTrack,
    Command::InsertScene,
];

/// What a new one is made of: the songs or the patterns of the set, from their window; the sidebar's list of the mode
/// shown; the patterns of the clip whose page is shown; or what Arrange's cursor is on, by the command that adds there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UiAdding {
    Song,
    Pattern,
    SidebarItem,
    ClipPattern,
    Arranged(Command),
}

impl UiWindow {
    /// What a new one is made of where the keys go; none where nothing is added.
    pub(super) fn adding(&self, keys_in: KeyScope) -> Option<UiAdding> {
        let is_in_sidebar = self.session.navigation.region().is_in_sidebar();
        match keys_in {
            KeyScope::Dialog => match self.session.dialog()? {
                OpenDialog::Songs(_) => Some(UiAdding::Song),
                OpenDialog::Patterns(_) => {
                    self.adds_pattern_in_window().then_some(UiAdding::Pattern)
                }
                _ => None,
            },
            KeyScope::Page if *self.page_address() == PageAddress::Arrange => {
                self.adding_on_arrange().map(UiAdding::Arranged)
            }
            KeyScope::Page => self.has_clip_patterns().then_some(UiAdding::ClipPattern),
            KeyScope::SidebarList | KeyScope::Filter | KeyScope::Bar => {
                let is_added_to = is_in_sidebar && self.shown_mode().list().is_added_to;
                is_added_to.then_some(UiAdding::SidebarItem)
            }
            KeyScope::CarriedRow => None,
        }
    }

    /// Whether the window of the patterns is open and a pattern can be added in it.
    pub(super) fn adds_pattern_in_window(&self) -> bool {
        let window = self.session.patterns_window();
        window.is_some_and(|window| window.can_add(&self.session.document))
    }

    /// The command that adds where Arrange's cursor is; none on the corner.
    fn adding_on_arrange(&self) -> Option<Command> {
        let context = CommandContext::of(self.arrange_facts());
        ARRANGE_COMMANDS.into_iter().find(|command| command.availability(&context).can_act())
    }

    /// Make a new one of what the cursor is on.
    pub(super) fn add_here(&mut self) {
        match self.adding(self.key_scope()) {
            Some(UiAdding::Song) => self.run_operation(&NEW_SONG, Request::new(Target::Song)),
            Some(UiAdding::Pattern) => {
                if let Some(reply) = self.session.add_pattern_from_window() {
                    self.answer_prompt(reply);
                }
            }
            Some(UiAdding::SidebarItem) => self.add_to_list(),
            Some(UiAdding::ClipPattern) => self.add_clip_pattern(),
            Some(UiAdding::Arranged(command)) => perform(self, command, None),
            None => {}
        }
    }
}
