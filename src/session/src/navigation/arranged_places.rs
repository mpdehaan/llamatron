// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's cursor after a change of the set that took away the scene or the track it is on, such as Undo of a drop that
//! added one: on what is now at that place.

use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::Song;

use crate::navigation::focus::Focus;

/// The places in the song, from 0, of the scene and of the track that Arrange's cursor is on, the track in Arrange's
/// order, read before a change of the set; none of either where the cursor is on none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ArrangedPlaces {
    scene: Option<usize>,
    track: Option<usize>,
}

/// The scene the cursor is in the row of; none where it is in none.
fn cursor_scene(cursor: &Focus) -> Option<SceneId> {
    match *cursor {
        Focus::AddTrack { scene, .. } => scene,
        _ => cursor.row_scene(),
    }
}

/// The song's tracks in Arrange's order, by their ids.
fn shown_track_ids(song: &Song) -> Vec<TrackId> {
    song.shown_tracks().into_iter().map(|track| track.id()).collect()
}

/// The item of a list that was the cursor's where the list still has it, else the one now at its place, or the last;
/// none where the list is empty or the item had no place in it.
fn item_at_place<Id: Copy + PartialEq>(ids: &[Id], own: Id, place: Option<usize>) -> Option<Id> {
    if ids.contains(&own) {
        return Some(own);
    }
    let last = ids.len().checked_sub(1)?;
    ids.get(place?.min(last)).copied()
}

impl ArrangedPlaces {
    /// The places of what a cursor of Arrange is on, in the song shown.
    pub(crate) fn new(song: &Song, cursor: Option<&Focus>) -> ArrangedPlaces {
        let scene = cursor.and_then(cursor_scene);
        let track = cursor.and_then(Focus::column_track);
        ArrangedPlaces {
            scene: scene.and_then(|id| song.scene_index(id)),
            track: track.and_then(|id| shown_track_ids(song).iter().position(|each| *each == id)),
        }
    }

    /// Where a cursor of Arrange goes after the change: where it was, where the song still has what it is on; else to the
    /// scene or the track now at its place, to the header of the one that is left where the song has no other of the
    /// other kind, and to the song's own square where it has neither.
    pub(crate) fn cursor_after(self, song: &Song, cursor: &Focus) -> Focus {
        let scene_ids: Vec<SceneId> = song.scenes().iter().map(|scene| scene.id()).collect();
        let scene = cursor_scene(cursor).and_then(|id| item_at_place(&scene_ids, id, self.scene));
        let track = cursor
            .column_track()
            .and_then(|id| item_at_place(&shown_track_ids(song), id, self.track));
        let header = || match (track, scene) {
            (Some(track), _) => Focus::TrackHeader(track),
            (None, Some(scene)) => Focus::SceneHeader(scene),
            (None, None) => Focus::Corner,
        };
        match (cursor, track, scene) {
            (Focus::Clip { .. }, Some(track), Some(scene)) => Focus::Clip { track, scene },
            (&Focus::AddTrack { is_drums, .. }, _, Some(_)) => Focus::AddTrack { is_drums, scene },
            (Focus::AddTrack { scene: Some(_), .. }, _, None)
            | (Focus::Clip { .. } | Focus::TrackHeader(_) | Focus::SceneHeader(_), _, _) => {
                header()
            }
            _ => cursor.clone(),
        }
    }
}
