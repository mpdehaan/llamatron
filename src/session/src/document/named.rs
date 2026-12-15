// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renames, copies and deletes an item a list shows, through the model's one Rename, Copy and Delete, the current song
//! following its own rename and deletion.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::Setlist;

use crate::document::Document;

impl Document {
    /// Renames an item, refused, nothing changed, where the model refuses the name; whether it changed, which it does
    /// not where the name is its own already.
    pub fn rename(&mut self, item: &ListedItem, new: &str) -> Result<bool, Refused> {
        if item.own_name(self.scope()).as_deref() == Some(new) {
            return Ok(false);
        }
        let is_current = *item == ListedItem::song(self.current_song_name());
        self.change_set_in(|scope| item.rename(scope, new))?;
        if is_current {
            self.select_song(new);
        }
        Ok(true)
    }

    /// Copies an item of a section a list shows under a name made from its own; the copy's name.
    pub fn copy_named(&mut self, section: &str, name: &str) -> Result<String, String> {
        let mut copy = Ok(String::new());
        self.change_set_where(|setlist| {
            copy = setlist.copy_listed(section, name);
            copy.is_ok()
        });
        copy.map_err(ValueError::into_message)
    }

    /// Deletes an item, which the caller has asked about; the current song, deleted, gives way to the one before it.
    pub fn delete(&mut self, item: &ListedItem) -> Result<(), Refused> {
        let songs = self.setlist().names_of(SetSectionWords::SONGS);
        let current = songs.iter().position(|each| *each == self.current_song_name());
        let is_current = *item == ListedItem::song(self.current_song_name());
        self.change_set_in(|scope| item.delete(scope))?;
        if let Some(at) = current.filter(|_| is_current) {
            let songs = self.setlist().names_of(SetSectionWords::SONGS);
            if let Some(chosen) = songs.get(at.saturating_sub(1).min(songs.len().saturating_sub(1)))
            {
                self.select_song(chosen);
            }
        }
        Ok(())
    }

    /// What a list of a section offers to do to an item: a copy of anything the section shows, such as a factory
    /// groove, and the rest only to an item the set holds.
    pub fn actions_on(&self, section: &str, name: &str) -> Vec<ListActionKind> {
        let is_held = self.setlist().item(section, name).is_some();
        let is_shown = is_held || self.setlist().names_of(section).iter().any(|each| each == name);
        let offered = |kind: &ListActionKind| match kind {
            ListActionKind::Add => false,
            ListActionKind::Copy => is_shown,
            _ => is_held,
        };
        Setlist::actions(section).iter().map(|action| action.kind).filter(offered).collect()
    }
}
