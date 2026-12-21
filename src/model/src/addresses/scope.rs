// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set and the song a page is on, with the global settings every set is edited under, as an address reads them and
//! as a change edits them.

use crate::objects::global::GlobalSettings;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;

/// The set as an address reads it, the song it is on, and the global settings.
#[derive(Clone, Copy)]
pub struct ReadScope<'a> {
    setlist: &'a Setlist,
    global: &'a GlobalSettings,
    song_name: &'a str,
    song: &'a Song,
}

impl<'a> ReadScope<'a> {
    /// The set on one of its songs, under the global settings; None where the set holds no song of that name.
    pub fn new(
        setlist: &'a Setlist,
        global: &'a GlobalSettings,
        song_name: &'a str,
    ) -> Option<ReadScope<'a>> {
        let song = setlist.song(song_name)?;
        Some(ReadScope { setlist, global, song_name, song })
    }

    pub fn setlist(&self) -> &'a Setlist {
        self.setlist
    }

    pub fn global(&self) -> &'a GlobalSettings {
        self.global
    }

    pub fn song(&self) -> &'a Song {
        self.song
    }

    pub fn song_name(&self) -> &'a str {
        self.song_name
    }
}

/// The set as a change edits it, the global settings beside it, and the song it is on, which follows the song's own
/// rename and deletion so that the change ends on a song the set holds.
pub struct EditScope<'a> {
    pub setlist: &'a mut Setlist,
    pub global: &'a mut GlobalSettings,
    pub song: String,
}

impl EditScope<'_> {
    pub fn song(&mut self) -> Option<&mut Song> {
        self.setlist.song_mut(&self.song)
    }

    /// The set as it stands in the change so far, read on the same song; None where the set holds no such song.
    pub fn read_scope(&self) -> Option<ReadScope<'_>> {
        ReadScope::new(self.setlist, self.global, &self.song)
    }
}
