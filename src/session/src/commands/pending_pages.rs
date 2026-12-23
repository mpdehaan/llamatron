// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which object a person fills in before it changes the set each command opens a page of, such as the song wizard's new
//! song.

use llamatron_document::history::History;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_song_writing::new_song::NewSong;

use crate::navigation::page_address::PageAddress;
use crate::set_session::SetSession;

/// The object a command starts for the open set, a new song's tunes and chords drawn from a random number of their own;
/// none for a command that opens no such page.
fn started_by(command: Command, document: &mut Document) -> Option<SharedPending> {
    match command {
        Command::SongWizard => {
            let tunes_seed = document.random().getrandbits(u32::BITS) as i64;
            Some(SharedPending::new(NewSong::from_set(document.setlist(), tunes_seed)))
        }
        _ => None,
    }
}

/// The page a command opens: that of the object of its kind a person is filling in, where its page is open already, else
/// that of a new one.
pub(crate) fn pending_page(session: &mut SetSession, command: Command) -> Option<PageAddress> {
    let new = started_by(command, &mut session.document)?;
    let is_same_kind =
        |address: &&PageAddress| address.pending().is_some_and(|object| object.is_same_kind(&new));
    let mut open = session.navigation.trail().pages().map(|visit| &visit.address);
    let filled_in = open.find(is_same_kind).cloned();
    Some(filled_in.unwrap_or_else(|| PageAddress::Pending(History::new(new))))
}
