// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which object a person fills in before it changes the set each command opens a page of, such as the song wizard's new
//! song.

use llamatron_document::history::History;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_song_writing::new_song::NewSong;

use crate::navigation::page_address::PageAddress;
use crate::set_session::SetSession;

/// The object a command starts, for the set as it stands; none for a command that opens no such page.
fn started_by(command: Command, scope: ReadScope<'_>) -> Option<SharedPending> {
    match command {
        Command::SongWizard => Some(SharedPending::new(NewSong::new(scope.setlist()))),
        _ => None,
    }
}

/// The page a command opens: that of the object of its kind a person is filling in, where its page is open already, else
/// that of a new one.
pub(crate) fn pending_page(session: &SetSession, command: Command) -> Option<PageAddress> {
    let new = started_by(command, session.document.scope())?;
    let is_same_kind =
        |address: &&PageAddress| address.pending().is_some_and(|object| object.is_same_kind(&new));
    let mut open = session.navigation.trail().pages().map(|visit| &visit.address);
    let filled_in = open.find(is_same_kind).cloned();
    Some(filled_in.unwrap_or_else(|| PageAddress::Pending(History::new(new))))
}
