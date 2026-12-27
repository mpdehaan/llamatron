// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set and the song a page is on, with the global settings every set is edited under, as an address reads them and
//! as a change edits them.

use crate::commands::pending_object::SharedPending;
use crate::objects::global::GlobalSettings;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;

/// The set as an address reads it, the song it is on, the global settings, and, partway through a change, the pending
/// object as the change leaves it.
#[derive(Clone, Copy)]
pub struct ReadScope<'a> {
    setlist: &'a Setlist,
    global: &'a GlobalSettings,
    song_name: &'a str,
    song: &'a Song,
    pending: Option<&'a SharedPending>,
}

impl<'a> ReadScope<'a> {
    /// The set on one of its songs, under the global settings; None where the set holds no song of that name.
    pub fn new(
        setlist: &'a Setlist,
        global: &'a GlobalSettings,
        song_name: &'a str,
    ) -> Option<ReadScope<'a>> {
        let song = setlist.song(song_name)?;
        Some(ReadScope { setlist, global, song_name, song, pending: None })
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

    /// The pending object as the change under way leaves it; none where no change has changed one.
    pub fn pending(&self) -> Option<&'a SharedPending> {
        self.pending
    }
}

/// The set as a change edits it, the global settings beside it, and the song it is on, which follows the song's own
/// rename and deletion so that the change ends on a song the set holds; and the pending object as the change leaves it,
/// where it changed one.
pub struct EditScope<'a> {
    pub setlist: &'a mut Setlist,
    pub global: &'a mut GlobalSettings,
    pub song: String,
    pub pending: Option<SharedPending>,
    renamed_device: Option<RenamedDevice>,
}

/// A MIDI device's name before a change and after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenamedDevice {
    pub name: String,
    pub new_name: String,
}

impl RenamedDevice {
    /// Every track of a set that names the device names it by its new name.
    pub fn rename_in(&self, setlist: &mut Setlist) {
        setlist.replace_midi_device(&self.name, Some(&self.new_name));
    }
}

impl<'a> EditScope<'a> {
    /// The set to edit on one of its songs, under the global settings, no pending object changed.
    pub fn new(
        setlist: &'a mut Setlist,
        global: &'a mut GlobalSettings,
        song: String,
    ) -> EditScope<'a> {
        EditScope { setlist, global, song, pending: None, renamed_device: None }
    }

    /// Every track of the set that names a MIDI device names it by its new name, in the steps of the set's undo history
    /// too, since no undo takes back what is changed of a device.
    pub(crate) fn rename_midi_device(&mut self, renamed: RenamedDevice) {
        renamed.rename_in(self.setlist);
        self.renamed_device = Some(renamed);
    }

    /// The MIDI device that the change renamed; none where it renamed none.
    pub fn renamed_device(&self) -> Option<&RenamedDevice> {
        self.renamed_device.as_ref()
    }

    pub fn song(&mut self) -> Option<&mut Song> {
        self.setlist.song_mut(&self.song)
    }

    /// The set as it stands in the change so far, read on the same song; None where the set holds no such song.
    pub fn read_scope(&self) -> Option<ReadScope<'_>> {
        let scope = ReadScope::new(self.setlist, self.global, &self.song)?;
        Some(ReadScope { pending: self.pending.as_ref(), ..scope })
    }
}
