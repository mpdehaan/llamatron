// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one Rename and the one Delete of an item a list shows, which is an item of one of the set's sections by its name,
//! or a track or a scene of the song by its id.

use llamatron_core::data::Data;
use llamatron_core::editing::listing::ListActionRequest;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::SceneRef;
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::naming::{name_refusal, MAX_NAME_LENGTH};
use crate::objects::scene;

/// An item a list shows, by what reaches it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListedItem {
    Named { section: &'static str, name: String },
    Track(TrackId),
    Scene(SceneId),
}

impl ListedItem {
    /// A song of the set, by its name.
    pub fn song(name: &str) -> ListedItem {
        ListedItem::Named { section: SetSectionWords::SONGS, name: name.to_string() }
    }

    /// The item's own name, as its rename's box first shows it; none where the song has no such track or scene.
    pub fn own_name(&self, scope: ReadScope<'_>) -> Option<String> {
        let song = scope.song();
        match self {
            ListedItem::Named { name, .. } => Some(name.clone()),
            ListedItem::Track(id) => song.track(*id).map(|_| song.track_own_name(*id)),
            ListedItem::Scene(id) => song.scene_index(*id).map(|at| song.scene_own_name(at)),
        }
    }

    /// The name a person sees the item by: a track's or a scene's display name.
    pub fn shown_name(&self, scope: ReadScope<'_>) -> Option<String> {
        let song = scope.song();
        match self {
            ListedItem::Named { name, .. } => Some(name.clone()),
            ListedItem::Track(id) => song.track(*id).map(|_| song.track_name(*id)),
            ListedItem::Scene(id) => song.scene_index(*id).map(|at| song.scene_name(at)),
        }
    }

    /// Renames the item, refused, nothing changed, where the name is: a named item's where it is empty, too long or
    /// another's of its section; a track's or a scene's where its Name setting refuses it. A track's patterns grouped
    /// under its name follow it.
    pub fn rename(&self, scope: &mut EditScope<'_>, new: &str) -> Result<(), Refused> {
        match self {
            ListedItem::Named { section, name } => {
                let mut taken = scope.setlist.names_taken(section);
                taken.retain(|each| each != name);
                let most = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
                if let Some(refusal) = name_refusal(new, most, &taken) {
                    return Err(Refused::said(refusal));
                }
                let request = ListActionRequest::Rename { name, new };
                scope.setlist.perform(section, request).map(|_| ()).map_err(said)
            }
            ListedItem::Track(id) => scope.setlist.rename_track(scope.song, *id, new).map_err(said),
            ListedItem::Scene(id) => {
                let Some(index) = scope.read_scope().and_then(|read| read.song().scene_index(*id))
                else {
                    return Ok(());
                };
                SceneRef { index }.write(scope, scene::NAME.id(), Some(Data::text(new)))
            }
        }
    }

    /// Deletes the item: a named item out of its section and of everything that uses it, where the set takes it out;
    /// a track or a scene with its clips.
    pub fn delete(&self, scope: &mut EditScope<'_>) -> Result<(), Refused> {
        match self {
            ListedItem::Named { section, name } => {
                let request = ListActionRequest::Delete { name };
                scope.setlist.perform(section, request).map(|_| ()).map_err(said)
            }
            ListedItem::Track(id) => {
                if let Some(song) = scope.song() {
                    song.remove_track(*id);
                }
                Ok(())
            }
            ListedItem::Scene(id) => {
                let song = scope.song();
                if let Some((index, song)) =
                    song.and_then(|song| Some((song.scene_index(*id)?, song)))
                {
                    song.remove_scene(index);
                }
                Ok(())
            }
        }
    }
}

/// A refusal said in a line, from the set's.
fn said(error: ValueError) -> Refused {
    Refused::said(error.into_message())
}
